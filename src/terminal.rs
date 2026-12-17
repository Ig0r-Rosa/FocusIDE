//! Terminal na direita: 30% da janela, fundo 60%.
//! Dois painéis: shell interativo e tarefas (build/run).

use std::path::{Path, PathBuf};

use gtk4::glib::{ControlFlow, object::ObjectExt};
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use vte4::prelude::*;

use crate::ui::Ui;

const ROOT: &str = "term-root";
const PID: &str = "term-child-pid";
const PART: i32 = 30;

#[derive(Clone, Copy)]
pub enum Kind {
    Shell,
    Task,
}

pub fn mount(overlay: &gtk4::Overlay, ui: &Ui) {
    let shell = panel();
    let task = panel();
    overlay.add_overlay(&shell);
    overlay.add_overlay(&task);
    *ui.term_shell.borrow_mut() = Some(shell);
    *ui.term_task.borrow_mut() = Some(task);
}

pub fn toggle_shell(ui: &Ui) {
    let Some(panel) = ui.term_shell.borrow().clone() else { return };
    if panel.is_visible() {
        hide(&panel, ui);
        return;
    }
    let Some(root) = ui.state.borrow().root.clone() else {
        crate::actions::show_message(ui, "Abra um projeto antes.");
        return;
    };
    hide_kind(ui, Kind::Task);
    ensure_shell(&panel, &root);
    show_panel(&panel);
}

/// Roda um comando no terminal de tarefas e espera uma tecla ao final.
pub fn run(ui: &Ui, line: &str) {
    let Some(panel) = ui.term_task.borrow().clone() else { return };
    let Some(root) = ui.state.borrow().root.clone() else {
        crate::actions::show_message(ui, "Abra um projeto antes.");
        return;
    };
    let cmd = format!(
        "set +e; export FOCUSIDE_HOLD=1; {line}; status=$?; echo; if [ $status -eq 0 ]; then echo 'Rodou!'; else echo \"Saiu com erro ($status).\"; fi; echo 'Pressione uma tecla para fechar.'; read -n 1"
    );
    hide_kind(ui, Kind::Shell);
    open_cmd(&panel, &root, &cmd);
}


fn open_cmd(panel: &gtk4::Box, root: &Path, line: &str) {
    spawn_in(panel, root, &["/bin/bash", "-lc", line]);
    remember(panel, root);
    show_panel(panel);
}

/// Roda o build no terminal de tarefas, mostrando saída e erros.
pub fn run_build(ui: &Ui) {
    let Some(panel) = ui.term_task.borrow().clone() else { return };
    let Some(root) = ui.state.borrow().root.clone() else {
        crate::actions::show_message(ui, "Abra um projeto antes.");
        return;
    };
    hide_kind(ui, Kind::Shell);
    let line = "set +e; export FOCUSIDE_HOLD=1; echo 'Compilando...'; echo; ./scripts/build.sh; status=$?; echo; if [ $status -eq 0 ]; then echo 'Compilou!'; else echo \"Falhou ($status).\"; fi; echo 'Pressione uma tecla para fechar.'; read -n 1";
    open_cmd(&panel, &root, line);
}

fn hide_kind(ui: &Ui, kind: Kind) {
    let panel = match kind {
        Kind::Shell => ui.term_shell.borrow().clone(),
        Kind::Task => ui.term_task.borrow().clone(),
    };
    if let Some(panel) = panel {
        panel.set_visible(false);
    }
}

fn panel() -> gtk4::Box {
    let panel = gtk4::Box::new(Orientation::Vertical, 0);
    unsafe { panel.set_data(PID, std::rc::Rc::new(std::cell::Cell::new(None::<i32>))) };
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

fn show_panel(panel: &gtk4::Box) {
    panel.set_visible(true);
    focus_child(panel);
}

fn focus_child(panel: &gtk4::Box) {
    if let Some(child) = panel.first_child() {
        child.grab_focus();
    }
}

fn ensure_shell(panel: &gtk4::Box, root: &Path) {
    if same_root(panel, root) {
        return;
    }
    spawn_in(panel, root, &["/bin/bash"]);
    remember(panel, root);
}

fn spawn_in(panel: &gtk4::Box, root: &Path, cmd: &[&str]) {
    stop_child(panel);
    clear(panel);
    let term = make(root, cmd, panel);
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
    set_pid(panel, None);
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

fn pid_cell(panel: &gtk4::Box) -> Option<std::rc::Rc<std::cell::Cell<Option<i32>>>> {
    let ptr = unsafe { panel.data::<std::rc::Rc<std::cell::Cell<Option<i32>>>>(PID) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn set_pid(panel: &gtk4::Box, pid: Option<i32>) {
    if let Some(cell) = pid_cell(panel) {
        cell.set(pid);
    }
}

fn stop_child(panel: &gtk4::Box) {
    let pid = pid_cell(panel).and_then(|cell| cell.take());
    if let Some(pid) = pid {
        terminate_process_group(pid);
    }
}

fn terminate_process_group(pid: i32) {
    // VTE starts the shell as the PTY session leader. Signal its process group
    // (scripts and commands inherit it) and the leader as a fallback.
    unsafe {
        libc::kill(-pid, libc::SIGTERM);
        libc::kill(pid, libc::SIGTERM);
        libc::kill(-pid, libc::SIGHUP);
    }
}

pub fn shutdown(ui: &Ui) {
    for panel in [ui.term_shell.borrow().clone(), ui.term_task.borrow().clone()]
        .into_iter()
        .flatten()
    {
        stop_child(&panel);
        panel.set_visible(false);
        clear(&panel);
    }
}

fn remember(panel: &gtk4::Box, root: &Path) {
    unsafe { panel.set_data(ROOT, root.to_path_buf()) };
}

fn stored(panel: &gtk4::Box) -> Option<PathBuf> {
    let ptr = unsafe { panel.data::<PathBuf>(ROOT) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn make(root: &Path, cmd: &[&str], panel: &gtk4::Box) -> vte4::Terminal {
    let term = vte4::Terminal::new();
    term.set_hexpand(true);
    term.set_vexpand(true);
    term.set_size(1, 1);
    term.set_scroll_on_output(true);
    paint(&term);
    bind_paste_shortcuts(&term);
    launch(&term, root, cmd, panel);
    term
}

fn bind_paste_shortcuts(term: &vte4::Terminal) {
    let keys = gtk4::EventControllerKey::new();
    keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let terminal = term.clone();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        let paste = key.name().is_some_and(|name| name.eq_ignore_ascii_case("v"))
            && modifiers.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
        if paste {
            terminal.paste_clipboard();
            gtk4::glib::Propagation::Stop
        } else {
            gtk4::glib::Propagation::Proceed
        }
    });
    term.add_controller(keys);
}

fn paint(term: &vte4::Terminal) {
    term.set_color_foreground(&color(205, 214, 244, 1.0));
    term.set_color_background(&color(17, 17, 27, 0.6));
}

fn color(red: u8, green: u8, blue: u8, alpha: f32) -> gtk4::gdk::RGBA {
    gtk4::gdk::RGBA::new(red as f32 / 255.0, green as f32 / 255.0, blue as f32 / 255.0, alpha)
}

fn launch(term: &vte4::Terminal, root: &Path, cmd: &[&str], panel: &gtk4::Box) {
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
        {
            let panel = panel.clone();
            let term = term.clone();
            move |result| match result {
                Ok(pid) => {
                    let current = panel
                        .first_child()
                        .and_then(|child| child.downcast::<vte4::Terminal>().ok())
                        .is_some_and(|child| child == term);
                    if current {
                        set_pid(&panel, Some(pid.0));
                    } else {
                        terminate_process_group(pid.0);
                    }
                }
                Err(_) => {}
            }
        },
    );
}


fn shell_env() -> Vec<String> {
    std::env::vars().map(|(key, value)| format!("{key}={value}")).collect()
}
