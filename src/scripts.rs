//! Lista scripts extras da pasta scripts/.

use std::path::Path;

/// Outros .sh, sem run, build e terminal.
pub fn extra_scripts(root: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(root.join("scripts")) else {
        return Vec::new();
    };
    let mut found: Vec<_> = entries.filter_map(|entry| extra_path(entry.ok()?.path())).collect();
    found.sort();
    found
}

fn extra_path(path: std::path::PathBuf) -> Option<std::path::PathBuf> {
    let name = path.file_name()?.to_str()?;
    let extra = path.extension().is_some_and(|ext| ext == "sh") && !is_main(name);
    extra.then_some(path)
}

fn is_main(name: &str) -> bool {
    matches!(name, "run.sh" | "build.sh")
}
