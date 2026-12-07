// GIMZZY - offline preload
//! Translates a shader container into the cache ahead of any run.
//!
//! Kept out of `shader_cache.rs` on purpose: that file's source is part of the
//! cache key (`shader_cache::build`), so a change to it would throw away every
//! translation made so far. This only calls what the run calls.

/// Puts the translation of `container` into the shader cache: `Ok(true)` if it
/// was there already, `Ok(false)` if it was translated now, `Err` if it does
/// not translate. The host is made first, as a run does: what the card can do
/// (wave size, view heap) is part of the cache key.
pub fn precompile(container: &[u8]) -> Result<bool, String> {
    let _ = crate::host::host();
    let misses = crate::shader_cache::counts().1;
    crate::shader_cache::host_shader(container)?;
    // (Counts other threads' misses too: the caller only adds them up.)
    Ok(crate::shader_cache::counts().1 == misses)
}
