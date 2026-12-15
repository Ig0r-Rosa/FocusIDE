//! Terminal na direita: 30% da janela, fundo 60%. Clique de novo fecha.

use std::path::{Path, PathBuf};

use gtk4::glib::{ControlFlow, object::ObjectExt};
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use vte4::prelude::*;

use crate::prompt;
use crate::ui::Ui;

const ROOT: &str = "term-root";
const PART: i32 = 30;

pub fn mount(overlay: &gtk4::Overlay, ui: &Ui) {
    let panel = panel();
    overlay.add_overlay(&panel);
    *ui.term.borrow_mut() = Some(panel);
}

pub fn toggle(ui: &Ui) {
    let Some(panel) = ui.term.borrow().clone() else { return };
    if panel.is_visible() {
        hide(&panel, ui);
        return;
    }
    match ui.state.borrow().root.clone() {
        Some(root) => open(&panel, &root),
        None => prompt::alert(&ui.window, "Abra um projeto antes."),
    }
}

/// Mostra o erro de compilação e espera uma tecla. Ao sair, o painel fecha.
pub fn show_log(ui: &Ui, text: &str) {
    let Some(panel) = ui.term.borrow().clone() else { return };
    let Some(root) = ui.state.borrow().root.clone() else { return };
    let line = read_line(&write_log(text));
    open_cmd(&panel, &root, &line);
}

fn write_log(text: &str) -> PathBuf {
    let path = std::env::temp_dir().join("focuside-build.txt");
    let _ = std::fs::write(&path, text);
    path
}

fn read_line(path: &Path) -> String {
    format!(
        "cat {}; echo; echo 'Pressione uma tecla para fechar.'; read -n 1",
        quote(&path.display().to_string())
    )
}

fn open_cmd(panel: &gtk4::Box, root: &Path, line: &str) {
    spawn_in(panel, root, &["/bin/bash", "-lc", line]);
    remember(panel, root);
    panel.set_visible(true);
    focus_child(panel);
}

fn panel() -> gtk4::Box {
    let panel = gtk4::Box::new(Orientation::Vertical, 0);
    panel.add_css_class("term-panel");
    panel.set_halign(Align::End);
    panel.set_valign(Align::Fill);
    panel.set_hexpand(false);
    panel.set_vexpand(true);
    panel.set_visible(false);
    panel.add_tick_callback(|panel, _| {
        fit_width(panel);
        ControlFlow::Continue
    });
    panel
}

fn fit_width(panel: &gtk4::Box) {
    let Some(parent) = panel.parent() else { return };
    let full = parent.width();
    if full <= 0 {
        return;
    }
    let width = (full * PART / 100).max(160);
    if panel.width_request() != width {
        panel.set_width_request(width);
    }
}

fn hide(panel: &gtk4::Box, ui: &Ui) {
    panel.set_visible(false);
    ui.editor.view.grab_focus();
}

fn open(panel: &gtk4::Box, root: &Path) {
    ensure(panel, root);
    panel.set_visible(true);
    focus_child(panel);
}

fn focus_child(panel: &gtk4::Box) {
    if let Some(child) = panel.first_child() {
        child.grab_focus();
    }
}

fn ensure(panel: &gtk4::Box, root: &Path) {
    if same_root(panel, root) {
        return;
    }
    spawn_in(panel, root, &["/bin/bash"]);
    remember(panel, root);
}

fn spawn_in(panel: &gtk4::Box, root: &Path, cmd: &[&str]) {
    clear(panel);
    let term = make(root, cmd);
    watch_exit(&term, panel);
    panel.append(&term);
}

fn watch_exit(term: &vte4::Terminal, panel: &gtk4::Box) {
    let panel = panel.clone();
    term.connect_child_exited(move |term, _| close_if_current(&panel, term));
}

fn close_if_current(panel: &gtk4::Box, term: &vte4::Terminal) {
    let Some(child) = panel.first_child() else { return };
    if child.downcast_ref::<vte4::Terminal>() != Some(term) {
        return;
    }
    panel.set_visible(false);
    clear(panel);
}

fn same_root(panel: &gtk4::Box, root: &Path) -> bool {
    panel.first_child().is_some() && stored(panel).as_deref() == Some(root)
}

fn clear(panel: &gtk4::Box) {
    while let Some(child) = panel.first_child() {
        panel.remove(&child);
    }
}

fn remember(panel: &gtk4::Box, root: &Path) {
    unsafe { panel.set_data(ROOT, root.to_path_buf()) };
}

fn stored(panel: &gtk4::Box) -> Option<PathBuf> {
    let ptr = unsafe { panel.data::<PathBuf>(ROOT) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn make(root: &Path, cmd: &[&str]) -> vte4::Terminal {
    let term = vte4::Terminal::new();
    term.set_hexpand(true);
    term.set_vexpand(true);
    term.set_size(1, 1);
    term.set_scroll_on_output(true);
    paint(&term);
    launch(&term, root, cmd);
    term
}

fn paint(term: &vte4::Terminal) {
    term.set_color_foreground(&color(205, 214, 244, 1.0));
    term.set_color_background(&color(17, 17, 27, 0.6));
}

fn color(red: u8, green: u8, blue: u8, alpha: f32) -> gtk4::gdk::RGBA {
    gtk4::gdk::RGBA::new(red as f32 / 255.0, green as f32 / 255.0, blue as f32 / 255.0, alpha)
}

fn launch(term: &vte4::Terminal, root: &Path, cmd: &[&str]) {
    let dir = root.to_string_lossy().into_owned();
    let env = shell_env();
    let refs: Vec<&str> = env.iter().map(String::as_str).collect();
    term.spawn_async(
        vte4::PtyFlags::DEFAULT,
        Some(dir.as_str()),
        cmd,
        &refs,
        gtk4::glib::SpawnFlags::DEFAULT,
        || {},
        -1,
        None::<&gtk4::gio::Cancellable>,
        |_| {},
    );
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn shell_env() -> Vec<String> {
    std::env::vars().map(|(key, value)| format!("{key}={value}")).collect()
}
