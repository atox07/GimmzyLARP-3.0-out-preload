// GIMZZY - menu shown when larp.exe is opened with no arguments (double click)
//! Asks what to do and starts the same commands one would type
//! (`larp preload <exe>`, `larp run <exe> --execute`) as a child process, so
//! each gets its own switches and defaults exactly as from the command line.

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;

fn ask(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
    line.trim().trim_matches('"').to_owned()
}

/// Where the game's exe is remembered: the data folder, outside the repository.
fn remembered() -> Option<PathBuf> {
    larp_core::Config::load().ok().map(|c| c.data_dir.join("last-exe.txt"))
}

fn load_exe() -> Option<PathBuf> {
    let text = std::fs::read_to_string(remembered()?).ok()?;
    let path = PathBuf::from(text.trim());
    path.is_file().then_some(path)
}

fn save_exe(exe: &Path) {
    if let Some(file) = remembered() {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, exe.to_string_lossy().as_bytes());
    }
}

/// The cache folder chosen here (shaders, pipelines), remembered beside the exe's path.
fn cache_file() -> Option<PathBuf> {
    larp_core::Config::load().ok().map(|c| c.data_dir.join("cache-dir.txt"))
}

fn load_cache_dir() -> Option<PathBuf> {
    let text = std::fs::read_to_string(cache_file()?).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| PathBuf::from(text))
}

fn choose_cache_dir() -> Option<PathBuf> {
    let now = load_cache_dir()
        .or_else(|| larp_core::Config::load().ok().map(|c| c.cache_dir))
        .map_or_else(|| "(non so)".to_owned(), |p| p.display().to_string());
    println!("Cartella attuale di shader e pipeline: {now}");
    println!("I file nuovi vanno nella cartella scelta, quelli vecchi restano dove sono:");
    println!("per tenerli, copia a mano il contenuto della vecchia cartella nella nuova.");
    println!("ATTENZIONE: anche i salvataggi andranno nella nuova cartella, in <cartella>\\data.");
    println!("Per tenere i vecchi salvataggi copia anche la vecchia cartella dati");
    println!("(%LOCALAPPDATA%\\larp\\data) dentro <cartella>\\data. Non cancellare <cartella>\\data.");
    let text = ask("Nuova cartella (vuoto = lascia com'e'): ");
    if text.is_empty() {
        return None;
    }
    let path = PathBuf::from(&text);
    if let Err(e) = std::fs::create_dir_all(&path) {
        println!("Non riesco a creare quella cartella: {e}");
        return None;
    }
    let file = cache_file()?;
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file, path.to_string_lossy().as_bytes());
    println!("Salvata: {}", path.display());
    Some(path)
}

fn choose_exe() -> Option<PathBuf> {
    loop {
        let text = ask("Trascina qui l'exe del gioco (o incolla il percorso) e premi Invio, 0 per uscire: ");
        if text == "0" {
            return None;
        }
        let path = PathBuf::from(&text);
        if path.is_file() {
            save_exe(&path);
            return Some(path);
        }
        println!("Non trovo quel file, riprova.");
    }
}

/// Runs `larp <args>` and waits for it.
fn start(args: &[&std::ffi::OsStr]) {
    let Ok(me) = std::env::current_exe() else {
        println!("Non riesco a trovare larp.exe.");
        return;
    };
    let mut command = std::process::Command::new(me);
    command.args(args);
    // The folder chosen in the menu, unless LARP_CACHE_DIR is already set by hand.
    if std::env::var_os("LARP_CACHE_DIR").is_none() {
        if let Some(dir) = load_cache_dir() {
            // Saves, storage and settings.ini go beside the cache, in `<cache>\data`.
            if std::env::var_os("LARP_DATA_DIR").is_none() {
                command.env("LARP_DATA_DIR", dir.join("data"));
            }
            command.env("LARP_CACHE_DIR", dir);
        }
    }
    match command.status() {
        Ok(status) if status.success() => println!("\nFinito."),
        Ok(status) => println!("\nTerminato con errore ({status})."),
        Err(e) => println!("\nNon riesco ad avviarlo: {e}"),
    }
}

pub fn run() -> Result<()> {
    let Some(mut exe) = load_exe().or_else(choose_exe) else {
        return Ok(());
    };
    loop {
        println!("\n=== larp ===");
        println!("Gioco: {}\n", exe.display());
        println!("  1) Preload a gioco spento (shader + pipeline)");
        println!("  2) Preload completo (anche le pipeline mai disegnate, piu' lento)");
        println!("  3) Avvia il gioco");
        println!("  4) Cambia exe del gioco");
        println!("  5) Cambia cartella di shader e pipeline");
        println!("  0) Esci\n");
        let exe_os = exe.as_os_str();
        match ask("Scelta: ").as_str() {
            "1" => start(&["preload".as_ref(), exe_os]),
            "2" => start(&["preload".as_ref(), exe_os, "--all".as_ref()]),
            "3" => start(&["run".as_ref(), exe_os, "--execute".as_ref()]),
            "4" => {
                if let Some(new) = choose_exe() {
                    exe = new;
                }
            }
            "5" => {
                choose_cache_dir();
            }
            "0" => return Ok(()),
            _ => println!("Scelta non valida."),
        }
    }
}
