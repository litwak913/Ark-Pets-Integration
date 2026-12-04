// Copyright (c) 2024, Litwak913
// At GPL-3.0 License

use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

/// Lists the `.jar` files directly inside `dir`.
pub fn get_jar_list(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = dir
        .read_dir()
        .with_context(|| format!("Failed to read dir: {}", dir.display()))?;

    let jars = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jar"));

    Ok(jars.collect())
}

/// Joins the paths into a classpath string, using the platform's path separator
/// (`;` on Windows, `:` elsewhere).
pub fn join_classpath(paths: &[PathBuf]) -> Result<String> {
    let joined = env::join_paths(paths).with_context(|| "Failed to join the classpath")?;
    joined
        .into_string()
        .map_err(|joined| anyhow!("Invalid UTF-8 path in classpath: {:?}", joined))
}
