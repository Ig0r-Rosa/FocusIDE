//! Abrir, criar e salvar projeto.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use gtk4::glib::object::ObjectExt;
use gtk4::prelude::*;
use gtk4::{Align, Button, Entry, Label, Orientation};

use crate::project::{self, Kind};
use crate::prompt;
use crate::ui::Ui;

#[derive(Clone, Copy)]
pub enum Choice {
    Open,
    Cpp,
    Rust,
    Empty,
}

const CAN_LEAVE: &str = "can-leave";

pub fn choices(ui: &Ui) -> gtk4::Box {
    menu_box(ui, false)
}

/// Menu Trocar no centro da janela. A grade de pastas continua aberta.
pub fn show_switch(ui: &Ui) {
    crate::browser::show_center(ui, &menu_box(ui, true));
}

fn menu_box(ui: &Ui, leave: bool) -> gtk4::Box {
    let host = gtk4::Box::new(Orientation::Vertical, 6);
    host.set_halign(Align::Center);
    host.set_valign(Align::Start);
    host.set_vexpand(false);
    remember_leave(&host, leave);
    show_main(&host, ui);
    host
}

fn show_main(host: &gtk4::Box, ui: &Ui) {
    clear(host);
    host.append(&choice(ui, host, "Abrir pasta", Choice::Open));
    host.append(&step_button(host, ui, "Novo", false));
    append_leave(host, ui);
}

fn append_leave(host: &gtk4::Box, ui: &Ui) {
    if can_leave(host) {
        host.append(&leave_button(ui));
    }
}

fn leave_button(ui: &Ui) -> Button {
    let button = choice_button("Voltar");
    let ui = ui.clone();
    button.connect_clicked(move |_| hide_switch(&ui));
    button
}

fn hide_switch(ui: &Ui) {
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || crate::browser::hide_center(&ui));
}

fn remember_leave(host: &gtk4::Box, leave: bool) {
    unsafe { host.set_data(CAN_LEAVE, leave) };
}

fn can_leave(host: &gtk4::Box) -> bool {
    let Some(flag) = (unsafe { host.data::<bool>(CAN_LEAVE) }) else { return false };
    *unsafe { flag.as_ref() }
}

fn show_new(host: &gtk4::Box, ui: &Ui) {
    clear(host);
    host.append(&choice(ui, host, "Vazio", Choice::Empty));
    host.append(&choice(ui, host, "Template Rust", Choice::Rust));
    host.append(&choice(ui, host, "Template C++", Choice::Cpp));
    host.append(&step_button(host, ui, "Voltar", true));
}

pub fn use_project(ui: &Ui, root: PathBuf) {
    let favorites = project::load_favorites(&root);
    let last = project::last_file(&root);
    remember_root(ui, &root, favorites);
    close_browser(ui);
    if last.as_deref().is_some_and(|path| open_file(ui, path)) {
        return;
    }
    crate::bar::set_title(&ui.title, &folder_name(&root));
    ui.stack.set_visible_child_name("blank");
}

fn remember_root(ui: &Ui, root: &std::path::Path, favorites: Vec<PathBuf>) {
    let mut state = ui.state.borrow_mut();
    state.root = Some(root.to_path_buf());
    state.folder = Some(root.to_path_buf());
    state.file = None;
    state.favorites = favorites;
    state.showing_favorites = false;
}

pub fn open_file(ui: &Ui, path: &std::path::Path) -> bool {
    if ui.editor.load(path).is_err() {
        prompt::alert(&ui.window, "Não é um arquivo de texto.");
        return false;
    }
    ui.state.borrow_mut().file = Some(path.to_path_buf());
    if let Some(root) = ui.state.borrow().root.clone() {
        project::remember_file(&root, path);
    }
    ui.stack.set_visible_child_name("editor");
    show_file_title(ui, path);
    true
}

/// Título: nome do projeto - nome do arquivo, sem o caminho da pasta.
fn show_file_title(ui: &Ui, path: &std::path::Path) {
    let title = format!("{} - {}", project_label(ui), folder_name(path));
    crate::bar::set_title(&ui.title, &title);
}

fn project_label(ui: &Ui) -> String {
    match ui.state.borrow().root.as_deref() {
        Some(root) => folder_name(root),
        None => "FocusIDE".to_string(),
    }
}

/// Salva o arquivo aberto e roda scripts/run.sh. O terminal espera uma tecla.
pub fn execute(ui: &Ui) {
    save(ui);
    let Some(root) = ui.state.borrow().root.clone() else {
        prompt::alert(&ui.window, "Abra um projeto antes.");
        return;
    };
    launch_run(ui, &root);
}

/// Ctrl+clique abre o script. O clique normal do Executar continua rodando.
pub fn open_script(ui: &Ui, name: &str) {
    let Some(root) = need_root(ui) else { return };
    open_path(ui, &root.join("scripts").join(name));
}

pub fn show_scripts(menu: &gtk4::MenuButton, ui: &Ui) {
    let Some(popover) = menu.popover() else { return };
    popover.set_child(Some(&script_list(ui)));
}

fn script_list(ui: &Ui) -> gtk4::Box {
    let column = gtk4::Box::new(Orientation::Vertical, 4);
    column.set_margin_top(6);
    column.set_margin_bottom(6);
    column.set_margin_start(6);
    column.set_margin_end(6);
    match ui.state.borrow().root.clone() {
        Some(root) => list_extra(&column, ui, &root),
        None => column.append(&Label::new(Some("Abra um projeto"))),
    }
    column
}

fn list_extra(column: &gtk4::Box, ui: &Ui, root: &std::path::Path) {
    let extras = crate::scripts::extra_scripts(root);
    if extras.is_empty() {
        column.append(&Label::new(Some("Nenhum script extra")));
        return;
    }
    for path in extras {
        column.append(&script_button(ui, path));
    }
}

fn script_button(ui: &Ui, path: PathBuf) -> Button {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("script");
    let button = Button::with_label(name);
    arm_script(&button, ui, path);
    button
}

fn arm_script(button: &Button, ui: &Ui, path: PathBuf) {
    let click = script_click();
    let editing = Rc::new(Cell::new(false));
    watch_edit(&click, &editing, ui, &path);
    watch_run(&click, &editing, ui, path);
    button.add_controller(click);
}

fn script_click() -> gtk4::GestureClick {
    let click = gtk4::GestureClick::new();
    click.set_button(gtk4::gdk::BUTTON_PRIMARY);
    click.set_propagation_phase(gtk4::PropagationPhase::Capture);
    click
}

fn watch_edit(click: &gtk4::GestureClick, editing: &Rc<Cell<bool>>, ui: &Ui, path: &PathBuf) {
    let ui = ui.clone();
    let path = path.clone();
    let editing = editing.clone();
    click.connect_pressed(move |gesture, _, _, _| begin_script(gesture, &editing, &ui, &path));
}

fn begin_script(gesture: &gtk4::GestureClick, editing: &Cell<bool>, ui: &Ui, path: &std::path::Path) {
    let ctrl = holding_ctrl(gesture);
    editing.set(ctrl);
    if !ctrl {
        return;
    }
    gesture.set_state(gtk4::EventSequenceState::Claimed);
    close_popover(&gesture.widget());
    open_path(ui, path);
}

fn watch_run(click: &gtk4::GestureClick, editing: &Rc<Cell<bool>>, ui: &Ui, path: PathBuf) {
    let ui = ui.clone();
    let editing = editing.clone();
    click.connect_released(move |gesture, _, _, _| finish_script(gesture, &editing, &ui, &path));
}

fn finish_script(gesture: &gtk4::GestureClick, editing: &Cell<bool>, ui: &Ui, path: &std::path::Path) {
    gesture.set_state(gtk4::EventSequenceState::Claimed);
    if editing.get() {
        return;
    }
    close_popover(&gesture.widget());
    run_path(ui, path);
}

fn holding_ctrl(gesture: &gtk4::GestureClick) -> bool {
    gesture.current_event_state().contains(gtk4::gdk::ModifierType::CONTROL_MASK)
}

fn close_popover(widget: &Option<gtk4::Widget>) {
    let Some(start) = widget else { return };
    let mut current = start.clone();
    while let Some(parent) = current.parent() {
        if let Some(pop) = parent.downcast_ref::<gtk4::Popover>() {
            pop.popdown();
            return;
        }
        current = parent;
    }
}

fn open_path(ui: &Ui, path: &std::path::Path) {
    if !path.is_file() {
        prompt::alert(&ui.window, "Não achei o script.");
        return;
    }
    save(ui);
    let _ = open_file(ui, path);
}

fn run_path(ui: &Ui, path: &std::path::Path) {
    let Some(root) = need_root(ui) else { return };
    save(ui);
    if let Err(err) = crate::scripts::run_file(&root, path) {
        prompt::alert(&ui.window, &format!("Não abriu o terminal: {err}"));
    }
}

fn need_root(ui: &Ui) -> Option<PathBuf> {
    let root = ui.state.borrow().root.clone();
    if root.is_none() {
        prompt::alert(&ui.window, "Abra um projeto antes.");
    }
    root
}

/// Salva e roda scripts/build.sh. A mensagem fica na própria janela.
pub fn compile(ui: &Ui) {
    save(ui);
    let Some(root) = need_root(ui) else { return };
    if !root.join("scripts/build.sh").is_file() {
        prompt::alert(&ui.window, "Não achei scripts/build.sh.");
        return;
    }
    show_note(ui, "Compilando...");
    watch_build(ui.clone(), root);
}

fn watch_build(ui: Ui, root: PathBuf) {
    let (send, recv) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(build_result(&root));
    });
    gtk4::glib::timeout_add_local(Duration::from_millis(150), move || take_build(&ui, &recv));
}

fn take_build(ui: &Ui, recv: &Receiver<Result<(), String>>) -> gtk4::glib::ControlFlow {
    match recv.try_recv() {
        Ok(Ok(())) => note_done(ui, "Compilou."),
        Ok(Err(text)) => fail_build(ui, &text),
        Err(std::sync::mpsc::TryRecvError::Disconnected) => fail_build(ui, "Não compilou.\n"),
        Err(std::sync::mpsc::TryRecvError::Empty) => gtk4::glib::ControlFlow::Continue,
    }
}

fn note_done(ui: &Ui, text: &str) -> gtk4::glib::ControlFlow {
    show_note(ui, text);
    gtk4::glib::ControlFlow::Break
}

fn fail_build(ui: &Ui, text: &str) -> gtk4::glib::ControlFlow {
    crate::browser::hide_center(ui);
    crate::terminal::show_log(ui, text);
    gtk4::glib::ControlFlow::Break
}

fn build_result(root: &std::path::Path) -> Result<(), String> {
    let out = std::process::Command::new("bash")
        .arg(root.join("scripts/build.sh"))
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| err.to_string())?;
    if out.status.success() { Ok(()) } else { Err(log_text(&out)) }
}

fn log_text(out: &std::process::Output) -> String {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    if text.trim().is_empty() { "Não compilou.\n".to_string() } else { text }
}

fn show_note(ui: &Ui, text: &str) {
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_halign(Align::Center);
    let label = Label::new(Some(text));
    label.set_halign(Align::Center);
    column.append(&label);
    column.append(&note_close(ui));
    crate::browser::show_center(ui, &column);
}

fn note_close(ui: &Ui) -> Button {
    let button = Button::with_label("Fechar");
    button.add_css_class("choice");
    let ui = ui.clone();
    button.connect_clicked(move |_| hide_note(&ui));
    button
}

fn hide_note(ui: &Ui) {
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || crate::browser::hide_center(&ui));
}

fn launch_run(ui: &Ui, root: &std::path::Path) {
    if !root.join("scripts/run.sh").is_file() {
        prompt::alert(&ui.window, "Não achei scripts/run.sh.");
        return;
    }
    if let Err(err) = crate::scripts::run_held(root, "./scripts/run.sh") {
        prompt::alert(&ui.window, &format!("Não abriu o terminal: {err}"));
    }
}

pub fn save(ui: &Ui) {
    let Some(path) = ui.state.borrow().file.clone() else {
        return;
    };
    if let Err(err) = ui.editor.save_to(&path) {
        prompt::alert(&ui.window, &format!("Não salvou: {err}"));
    }
}

fn step_button(host: &gtk4::Box, ui: &Ui, label: &str, back: bool) -> Button {
    let button = choice_button(label);
    let host = host.clone();
    let ui = ui.clone();
    button.connect_clicked(move |_| swap_step(&host, &ui, back));
    button
}

fn swap_step(host: &gtk4::Box, ui: &Ui, back: bool) {
    let host = host.clone();
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || show_step(&host, &ui, back));
}

fn show_step(host: &gtk4::Box, ui: &Ui, back: bool) {
    if back {
        show_main(host, ui);
    } else {
        show_new(host, ui);
    }
}

fn clear(host: &gtk4::Box) {
    while let Some(child) = host.first_child() {
        host.remove(&child);
    }
}

fn choice_button(label: &str) -> Button {
    let button = Button::with_label(label);
    button.add_css_class("choice");
    button.set_halign(Align::Fill);
    button.set_hexpand(true);
    if let Some(text) = button.child().and_downcast::<Label>() {
        text.set_xalign(0.5);
        text.set_halign(Align::Center);
    }
    button
}

fn choice(ui: &Ui, host: &gtk4::Box, label: &str, kind: Choice) -> Button {
    let button = choice_button(label);
    let ui = ui.clone();
    let host = host.clone();
    button.connect_clicked(move |_| run(&ui, &host, kind));
    button
}

fn run(ui: &Ui, host: &gtk4::Box, kind: Choice) {
    let ui = ui.clone();
    let host = host.clone();
    gtk4::glib::idle_add_local_once(move || start(&ui, &host, kind));
}

fn start(ui: &Ui, host: &gtk4::Box, kind: Choice) {
    match kind {
        Choice::Open => open_choice(ui),
        Choice::Cpp => ask_name(host, ui, Kind::Cpp),
        Choice::Rust => ask_name(host, ui, Kind::Rust),
        Choice::Empty => ask_name(host, ui, Kind::Empty),
    }
}

fn open_choice(ui: &Ui) {
    crate::browser::hide_center(ui);
    pick_open(ui);
}

fn pick_open(ui: &Ui) {
    let ui = ui.clone();
    let window = ui.window.clone();
    prompt::pick_folder(&window, move |path| use_project(&ui, path));
}

fn ask_name(host: &gtk4::Box, ui: &Ui, kind: Kind) {
    clear(host);
    host.append(&Label::new(Some("Nome do projeto")));
    let entry = Entry::new();
    entry.set_width_request(240);
    let error = quiet_error();
    host.append(&entry);
    host.append(&error);
    host.append(&name_row(host, ui, &entry, &error, kind));
    focus_later(entry);
}

fn quiet_error() -> Label {
    let label = Label::new(None);
    label.add_css_class("form-error");
    label.set_wrap(true);
    label.set_justify(gtk4::Justification::Center);
    label.set_visible(false);
    label
}

fn name_row(host: &gtk4::Box, ui: &Ui, entry: &Entry, error: &Label, kind: Kind) -> gtk4::Box {
    let row = gtk4::Box::new(Orientation::Horizontal, 8);
    row.set_halign(Align::Center);
    row.append(&name_back(host, ui));
    row.append(&name_ok(ui, entry, error, kind));
    bind_project_enter(entry, error, ui, kind);
    row
}

fn name_back(host: &gtk4::Box, ui: &Ui) -> Button {
    let button = choice_button("Voltar");
    let host = host.clone();
    let ui = ui.clone();
    button.connect_clicked(move |_| back_to_new(&host, &ui));
    button
}

fn back_to_new(host: &gtk4::Box, ui: &Ui) {
    let host = host.clone();
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || show_new(&host, &ui));
}

fn name_ok(ui: &Ui, entry: &Entry, error: &Label, kind: Kind) -> Button {
    let button = choice_button("Criar");
    let ui = ui.clone();
    let entry = entry.clone();
    let error = error.clone();
    button.connect_clicked(move |_| submit_project(&entry, &error, &ui, kind));
    button
}

fn bind_project_enter(entry: &Entry, error: &Label, ui: &Ui, kind: Kind) {
    let ui = ui.clone();
    let error = error.clone();
    entry.connect_activate(move |entry| submit_project(entry, &error, &ui, kind));
}

fn submit_project(entry: &Entry, error: &Label, ui: &Ui, kind: Kind) {
    let name = entry.text().trim().to_string();
    if !project::valid_name(&name) {
        show_error(error, "Nome inválido");
        return;
    }
    pick_parent(ui, error, name, kind);
}

fn pick_parent(ui: &Ui, error: &Label, name: String, kind: Kind) {
    let ui = ui.clone();
    let error = error.clone();
    let window = ui.window.clone();
    prompt::pick_folder(&window, move |parent| create_named(&ui, &error, &parent, &name, kind));
}

fn create_named(ui: &Ui, error: &Label, parent: &std::path::Path, name: &str, kind: Kind) {
    match project::create(parent, name, kind) {
        Ok(path) => use_project(ui, path),
        Err(err) => show_error(error, &err.to_string()),
    }
}

fn show_error(label: &Label, text: &str) {
    label.set_text(text);
    label.set_visible(true);
}

fn focus_later(entry: Entry) {
    gtk4::glib::idle_add_local_once(move || {
        entry.grab_focus();
    });
}

fn close_browser(ui: &Ui) {
    if let Some(panel) = ui.browser.borrow().clone() {
        crate::browser::close(&panel);
    }
}

fn folder_name(path: &std::path::Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("projeto")
        .to_string()
}
