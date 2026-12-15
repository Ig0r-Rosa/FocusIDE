//! Aviso e escolha de pasta do sistema.

use std::path::PathBuf;

use gtk4::prelude::*;
use gtk4::{AlertDialog, FileDialog, Window};

pub fn alert(parent: &impl IsA<Window>, message: &str) {
    AlertDialog::builder()
        .message(message)
        .build()
        .show(Some(parent));
}

pub fn pick_folder(parent: &(impl IsA<Window> + Clone + 'static), done: impl FnOnce(PathBuf) + 'static) {
    let dialog = FileDialog::builder().title("Escolher pasta").modal(true).build();
    dialog.set_initial_folder(Some(&gtk4::gio::File::for_path(projects_dir())));
    dialog.select_folder(Some(parent), None::<&gtk4::gio::Cancellable>, move |res| {
        if let Ok(file) = res {
            if let Some(path) = file.path() {
                done(path);
            }
        }
    });
}

fn projects_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let home = home.unwrap_or_else(|| PathBuf::from("."));
    let projetos = home.join("Projetos");
    if projetos.is_dir() { projetos } else { home }
}
