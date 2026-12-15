//! Pasta aberta, pasta atual e arquivo no editor.

use std::path::PathBuf;

#[derive(Default)]
pub struct State {
    pub root: Option<PathBuf>,
    pub folder: Option<PathBuf>,
    pub file: Option<PathBuf>,
    pub favorites: Vec<PathBuf>,
    pub showing_favorites: bool,
    pub file_mtime: Option<std::time::SystemTime>,
}
