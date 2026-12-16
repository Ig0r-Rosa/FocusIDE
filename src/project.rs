//! Cria projetos e guarda os arquivos favoritos.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub enum Kind {
    Empty,
    Cpp,
    Rust,
}

pub fn valid_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty() && !name.contains('/') && !name.contains('\0') && name != "." && name != ".."
}

pub fn create(parent: &Path, name: &str, kind: Kind) -> io::Result<PathBuf> {
    let name = name.trim();
    if !valid_name(name) {
        return Err(io::Error::other("Nome inválido"));
    }
    let dest = parent.join(name);
    if dest.exists() {
        return Err(io::Error::other("Já existe uma pasta com esse nome"));
    }
    match kind {
        Kind::Empty => write_empty(&dest)?,
        Kind::Cpp => copy_template("TemplateCpp", &dest)?,
        Kind::Rust => copy_template("TemplateRust", &dest)?,
    }
    Ok(dest)
}

pub fn ensure_scripts(root: &Path) {
    let dir = root.join("scripts");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let install = dir.join("instalar.sh");
    if !install.exists() {
        let _ = write_script(
            &dir,
            "instalar.sh",
            include_str!("../templates/TemplateCpp/scripts/instalar.sh"),
        );
    }
    let requirements = dir.join("requirements.txt");
    if !requirements.exists() {
        let _ = fs::write(
            requirements,
            "# Pacotes necessários do sistema, um por linha.\n",
        );
    }
}

pub fn load_favorites(root: &Path) -> Vec<PathBuf> {
    let file = root.join(".focuside/favoritos.txt");
    let Ok(text) = fs::read_to_string(file) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| root.join(line))
        .filter(|path| path.is_file())
        .collect()
}

/// Guarda o arquivo aberto para reabrir o projeto nele.
pub fn remember_file(root: &Path, file: &Path) {
    let Ok(rel) = file.strip_prefix(root) else { return };
    let dir = root.join(".focuside");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = fs::write(dir.join("ultimo.txt"), format!("{}\n", rel.display()));
}

pub fn last_file(root: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(root.join(".focuside/ultimo.txt")).ok()?;
    let rel = text.lines().next()?.trim();
    let path = root.join(rel);
    inside(root, &path).then_some(path)
}

pub fn forget_file(root: &Path) {
    let _ = fs::remove_file(root.join(".focuside/ultimo.txt"));
}

const RECENT_LIMIT: usize = 9;

pub fn remember_recent(root: &Path, file: &Path) {
    let Ok(relative) = file.strip_prefix(root) else { return };
    if !inside(root, file) {
        return;
    }
    let path = root.join(".focuside/recentes.txt");
    let mut files: Vec<PathBuf> = recent_files(root)
        .into_iter()
        .filter_map(|item| item.strip_prefix(root).ok().map(Path::to_path_buf))
        .filter(|item| item != relative)
        .collect();
    files.insert(0, relative.to_path_buf());
    files.truncate(RECENT_LIMIT);
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let text: String = files.iter().map(|item| format!("{}\n", item.display())).collect();
    let _ = fs::write(path, text);
}

pub fn recent_files(root: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(root.join(".focuside/recentes.txt")) else { return Vec::new() };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| root.join(line))
        .filter(|path| inside(root, path))
        .take(RECENT_LIMIT)
        .collect()
}

/// Guarda o último projeto aberto para reabrir na próxima vez.
pub fn remember_project(root: &Path) {
    let Some(file) = last_project_path() else { return };
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(file, format!("{}\n", root.display()));
}

pub fn forget_project() {
    let Some(file) = last_project_path() else { return };
    let _ = fs::remove_file(file);
}

pub fn last_project() -> Option<PathBuf> {
    let text = fs::read_to_string(last_project_path()?).ok()?;
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }
    let path = PathBuf::from(line);
    path.is_dir().then_some(path)
}

fn last_project_path() -> Option<PathBuf> {
    Some(std::env::var_os("HOME").map(PathBuf::from)?.join(".config/focuside/last_project.txt"))
}

fn inside(root: &Path, path: &Path) -> bool {
    path.is_file() && path.starts_with(root) && !has_parent(path)
}

fn has_parent(path: &Path) -> bool {
    path.components().any(|part| matches!(part, std::path::Component::ParentDir))
}

pub fn save_favorites(root: &Path, favorites: &[PathBuf]) -> io::Result<()> {
    let dir = root.join(".focuside");
    fs::create_dir_all(&dir)?;
    let lines = favorite_lines(root, favorites);
    fs::write(dir.join("favoritos.txt"), lines)
}

fn favorite_lines(root: &Path, favorites: &[PathBuf]) -> String {
    favorites
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .map(|rel| format!("{}\n", rel.display()))
        .collect()
}

fn write_empty(dest: &Path) -> io::Result<()> {
    let scripts = dest.join("scripts");
    fs::create_dir_all(&scripts)?;
    write_script(&scripts, "instalar.sh", include_str!("../templates/TemplateCpp/scripts/instalar.sh"))?;
    write_script(&scripts, "build.sh", "#!/usr/bin/env bash\necho \"Nada para compilar.\"\n")?;
    write_script(&scripts, "run.sh", "#!/usr/bin/env bash\necho \"Nada para executar.\"\n")?;
    fs::write(scripts.join("requirements.txt"), "# Pacotes do sistema. Um por linha.\n")
}

fn write_script(dir: &Path, name: &str, body: &str) -> io::Result<()> {
    let path = dir.join(name);
    fs::write(&path, body)?;
    make_executable(&path);
    Ok(())
}

fn copy_template(folder: &str, dest: &Path) -> io::Result<()> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates").join(folder);
    if !src.is_dir() {
        return Err(io::Error::other("Template não encontrado"));
    }
    copy_tree(&src, dest)
}

fn copy_tree(src: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        copy_entry(&entry?, dest)?;
    }
    Ok(())
}

fn copy_entry(entry: &fs::DirEntry, dest: &Path) -> io::Result<()> {
    let name = entry.file_name();
    if name == "target" || name == "compilado" || name == ".git" {
        return Ok(());
    }
    let to = dest.join(&name);
    if entry.file_type()?.is_dir() {
        return copy_tree(&entry.path(), &to);
    }
    fs::copy(entry.path(), &to)?;
    if to.extension().is_some_and(|ext| ext == "sh") {
        make_executable(&to);
    }
    Ok(())
}

fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = fs::metadata(path) else { return };
    let mut perms = meta.permissions();
    perms.set_mode(perms.mode() | 0o111);
    let _ = fs::set_permissions(path, perms);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejeita_nome_com_barra() {
        assert!(!valid_name("a/b"));
        assert!(valid_name("app"));
    }

    #[test]
    fn cria_projeto_vazio() {
        let dir = std::env::temp_dir().join(format!("focuside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let created = create(&dir, "vazio", Kind::Empty).unwrap();
        assert!(created.join("scripts/build.sh").is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}
