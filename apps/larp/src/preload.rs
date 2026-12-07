// GIMZZY - offline preload
//! `larp preload <exe>`: every shader of the game goes through the translator
//! into the shader cache with the title not running. Nothing of the title is
//! mapped or started; a later `larp run` finds the translations on disk.
//!
//! The cache key holds the card's properties, the `LARP_` switches and the
//! settings file's switches (`larp-gpu` `shader_cache::build`), so this sets up
//! the same things `run` does before it translates: the proven defaults
//! (`defaults.rs`, applied to `preload` too), the title's settings file, our
//! replacement shaders and the host device.

use std::collections::{BTreeMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use anyhow::Result;

use crate::shader::{MAX_FILE, sources};

/// Skip known texture, media and metadata files that cannot hold shaders.
fn may_hold_shaders(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        None => true,
        Some(ext) => !matches!(
            ext.to_ascii_lowercase().as_str(),
            "ttpf" | "png" | "jpg" | "jpeg" | "dds" | "bik" | "bk2" | "wem" | "bnk" | "xml" | "pri" | "config"
                | "alignmentchunk"
        ),
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One translation, a panic counted as that shader's failure.
fn contained(bytes: &[u8]) -> Result<bool, String> {
    match catch_unwind(AssertUnwindSafe(|| larp_hle::modules::d3d12x::precompile(bytes))) {
        Ok(result) => result,
        Err(payload) => {
            let why = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "non-string panic".into());
            Err(format!("translation panicked: {why}"))
        }
    }
}

pub fn run(exe: &Path, paths: Vec<PathBuf>, jobs: Option<usize>, all: bool, shaders_only: bool) -> Result<()> {
    use larp_hle::modules::d3d12x;

    if all {
        // SAFETY: before any pipeline code runs, which reads it once and lazily.
        unsafe { std::env::set_var("LARP_WARM", "0") };
    }

    let cfg = larp_core::Config::load()?;
    d3d12x::use_shader_cache(cfg.cache_subdir("shaders")?);
    // Our replacement shaders, as `run` opens them before the title starts.
    d3d12x::shader_replace::open().map_err(anyhow::Error::msg)?;

    // The title's settings file sets `LARP_` switches that are part of the cache
    // key: read as `run` reads it (its folder comes from the title's id).
    let title_dir = exe.parent().unwrap_or(Path::new("."));
    let manifest = std::fs::read_to_string(title_dir.join("MicrosoftGame.config")).unwrap_or_default();
    let title = larp_hle::runtime::Title::from_manifest(&manifest);
    let storage = cfg.data_subdir(&format!("{:08X}/storage", title.id))?;
    larp_hle::runtime::set_title(larp_hle::runtime::Title { storage, ..title });
    larp_hle::settings::load(larp_hle::runtime::title().settings_file());

    let roots = if paths.is_empty() { vec![title_dir.to_path_buf()] } else { paths };
    let threads = jobs.filter(|&n| n > 0).unwrap_or_else(|| {
        std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).max(1)
    });
    println!("preload: translating the game's shaders on {threads} threads (the game is not started)");

    // Counted first, from metadata alone, so progress has a total.
    let mut files = Vec::new();
    for root in &roots {
        for entry in walkdir::WalkDir::new(root).into_iter().filter_map(Result::ok) {
            if entry.file_type().is_file()
                && may_hold_shaders(entry.path())
                && entry.metadata().map_or(0, |m| m.len()) <= MAX_FILE
            {
                files.push(entry.into_path());
            }
        }
    }

    let started = Instant::now();
    let seen = Mutex::new(HashSet::new());
    let failed: Mutex<BTreeMap<String, (usize, String)>> = Mutex::new(BTreeMap::new());
    let (done, new) = (AtomicUsize::new(0), AtomicUsize::new(0));
    for (index, path) in files.iter().enumerate() {
        println!("{} shaders, file {} of {} ({:.0} s)", done.load(Ordering::Relaxed), index + 1, files.len(), started.elapsed().as_secs_f64());
        let Ok(data) = std::fs::read(path) else { continue };
        let jobs = sources(&data);
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..threads.min(jobs.len()) {
                s.spawn(|| {
                    while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        // Not a shader: not a failure either.
                        let Some(bytes) = job.bytes() else { continue };
                        let hash = blake3::hash(&bytes);
                        if !lock(&seen).insert(hash) {
                            continue;
                        }
                        match contained(&bytes) {
                            Ok(was_there) => {
                                if !was_there {
                                    new.fetch_add(1, Ordering::Relaxed);
                                }
                                let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                                if n % 1000 == 0 {
                                    println!("{n} shaders, {:.0} s", started.elapsed().as_secs_f64());
                                }
                            }
                            Err(why) => {
                                lock(&failed).entry(why).or_insert_with(|| (0, hash.to_hex()[..16].to_owned())).0 += 1;
                            }
                        }
                    }
                });
            }
        });
    }

    let failed = failed.into_inner().unwrap_or_else(|e| e.into_inner());
    let (done, new) = (done.load(Ordering::Relaxed), new.load(Ordering::Relaxed));
    println!(
        "preload done: {done} shaders in the cache ({new} new, {} already there), {} do not translate, {:.0} s",
        done.saturating_sub(new),
        failed.values().map(|f| f.0).sum::<usize>(),
        started.elapsed().as_secs_f64()
    );
    for (why, (n, example)) in failed {
        println!("  {n:>7}  {why}  (e.g. {example})");
    }
    if shaders_only {
        return Ok(());
    }

    // The pipelines the list of earlier runs names (`created-pipelines.bin`), made here with no
    // title running: their blobs are then on disk when the title creates them.
    println!("preload: making the pipelines earlier runs listed (the game is not started)");
    let began = Instant::now();
    let mut printed = Instant::now();
    let listed = d3d12x::preload_pipelines(|made, of| {
        if printed.elapsed().as_secs() >= 5 || made == of {
            printed = Instant::now();
            println!("{made} of {of} pipelines, {:.0} s", began.elapsed().as_secs_f64());
        }
    });
    if listed == 0 {
        println!("preload: no list of pipelines yet: play once, and the next preload will make them");
    } else {
        println!("preload done: {listed} listed pipelines made, {:.0} s", began.elapsed().as_secs_f64());
    }
    Ok(())
}
