//! Abre o terminal, roda o script e espera uma tecla.

use std::path::Path;
use std::process::{Command, Stdio};

const TERMS: [&str; 7] = [
    "kitty",
    "alacritty",
    "ghostty",
    "foot",
    "gnome-terminal",
    "konsole",
    "xterm",
];

pub fn run_held(root: &Path, script: &str) -> std::io::Result<()> {
    let term = find_term()?;
    spawn(&term, root, &hold(script))
}

/// Roda um arquivo de scripts/ e espera uma tecla.
pub fn run_file(root: &Path, path: &Path) -> std::io::Result<()> {
    let Some(rel) = path.strip_prefix(root).ok() else {
        return Err(std::io::Error::other("Script fora do projeto."));
    };
    run_held(root, &format!("./{}", quote(&rel.display().to_string())))
}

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
    matches!(name, "run.sh" | "build.sh" | "terminal.sh")
}

fn find_term() -> std::io::Result<String> {
    if let Some(name) = env_term() {
        return Ok(name);
    }
    TERMS
        .into_iter()
        .find(|name| on_path(name))
        .map(str::to_string)
        .ok_or_else(|| std::io::Error::other("Nenhum terminal encontrado."))
}

fn env_term() -> Option<String> {
    let name = std::env::var("TERMINAL").ok()?;
    on_path(&name).then_some(name)
}

fn on_path(name: &str) -> bool {
    let Ok(path) = std::env::var("PATH") else { return false };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

fn hold(script: &str) -> String {
    format!(
        "set +e; export FOCUSIDE_HOLD=1; {script}; echo; echo 'Pressione uma tecla para fechar.'; read -n 1"
    )
}

fn spawn(term: &str, root: &Path, line: &str) -> std::io::Result<()> {
    let mut cmd = Command::new(term);
    term_args(&mut cmd, term, root, line);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.spawn()?;
    Ok(())
}

fn term_args(cmd: &mut Command, term: &str, root: &Path, line: &str) {
    match term {
        "gnome-terminal" => gnome(cmd, root, line),
        "konsole" => konsole(cmd, root, line),
        "foot" => foot(cmd, root, line),
        "xterm" => xterm(cmd, root, line),
        _ => other(cmd, root, line),
    }
}

fn gnome(cmd: &mut Command, root: &Path, line: &str) {
    cmd.arg(format!("--working-directory={}", root.display()));
    cmd.args(["--", "bash", "-lc", line]);
}

fn konsole(cmd: &mut Command, root: &Path, line: &str) {
    cmd.arg("--workdir").arg(root).args(["-e", "bash", "-lc", line]);
}

fn foot(cmd: &mut Command, root: &Path, line: &str) {
    cmd.arg("--working-directory").arg(root).args(["bash", "-lc", line]);
}

fn xterm(cmd: &mut Command, root: &Path, line: &str) {
    let go = format!("cd {}; {line}", quote(&root.display().to_string()));
    cmd.args(["-e", "bash", "-lc", &go]);
}

fn other(cmd: &mut Command, root: &Path, line: &str) {
    cmd.arg("--working-directory").arg(root).args(["-e", "bash", "-lc", line]);
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}
