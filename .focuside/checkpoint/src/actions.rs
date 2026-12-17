//! Abrir, criar e salvar projeto.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::glib::object::ObjectExt;
use gtk4::prelude::*;
use gtk4::{Align, Button, Entry, Label, Orientation};

use crate::project::{self, Kind};
use crate::ui::Ui;

#[derive(Clone, Copy)]
pub enum Choice {
    Open,
    Cpp,
    Rust,
    Python,
    JavaScript,
    Empty,
}

const CAN_LEAVE: &str = "can-leave";

pub fn choices(ui: &Ui) -> gtk4::Box {
    menu_box(ui, false)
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
    host.append(&choice(ui, host, "Template Python", Choice::Python));
    host.append(&choice(ui, host, "Template JavaScript", Choice::JavaScript));
    host.append(&choice(ui, host, "Template Rust", Choice::Rust));
    host.append(&choice(ui, host, "Template C++", Choice::Cpp));
    host.append(&step_button(host, ui, "Voltar", true));
}

pub fn use_project(ui: &Ui, root: PathBuf) {
    project::remember_project(&root);
    project::ensure_scripts(&root);
    let _ = project::ensure_checkpoint(&root);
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
    ui.markdown_button.set_visible(false);
    ui.organize_button.set_sensitive(true);
    let mut state = ui.state.borrow_mut();
    state.root = Some(root.to_path_buf());
    state.folder = Some(root.to_path_buf());
    state.file = None;
    state.favorites = favorites;
    state.showing_favorites = false;
}

pub fn open_file(ui: &Ui, path: &std::path::Path) -> bool {
    open_file_with_mode(ui, path, is_markdown(path))
}

pub fn open_file_as_text(ui: &Ui, path: &std::path::Path) -> bool {
    open_file_with_mode(ui, path, false)
}

pub fn preview_html(ui: &Ui, path: &std::path::Path) {
    if !open_file_with_mode(ui, path, false) {
        return;
    }
    ui.editor.set_html_preview(path, true);
    ui.markdown_button.set_visible(true);
    ui.markdown_button.set_label("Editar HTML");
}

fn open_file_with_mode(ui: &Ui, path: &std::path::Path, preview: bool) -> bool {
    let markdown = is_markdown(path);
    let html = is_html(path);
    let load_result = if markdown && preview {
        ui.editor.load_without_focus(path)
    } else {
        ui.editor.load(path)
    };
    if load_result.is_err() {
        show_message(ui, "Não é um arquivo de texto.");
        return false;
    }
    ui.markdown_button.set_visible(markdown || html);
    ui.organize_button.set_sensitive(!markdown);
    ui.markdown_button.set_label(if markdown {
        if preview { "Editar MD" } else { "Preview MD" }
    } else {
        "Visualizar HTML"
    });
    ui.editor.set_markdown_preview(path, markdown && preview);
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let mut state = ui.state.borrow_mut();
    state.file = Some(path.to_path_buf());
    state.file_mtime = mtime;
    let root = state.root.clone();
    drop(state);
    if let Some(root) = root {
        project::remember_file(&root, path);
        project::remember_recent(&root, path);
        let checkpoint = project::has_checkpoint(&root)
            .then(|| (path.to_path_buf(), project::checkpoint_file(&root, path)));
        ui.editor.set_checkpoint(checkpoint);
    } else {
        ui.editor.set_checkpoint(None);
    }
    ui.stack.set_visible_child_name("editor");
    show_file_title(ui, path);
    true
}

pub fn toggle_markdown(ui: &Ui) {
    let Some(path) = ui.state.borrow().file.clone() else { return };
    if ui.editor.is_html_preview() {
        ui.editor.set_html_preview(&path, false);
        ui.markdown_button.set_label("Visualizar HTML");
        return;
    }
    if is_html(&path) {
        preview_html(ui, &path);
        return;
    }
    if !is_markdown(&path) {
        return;
    }
    let preview = !ui.editor.is_markdown_preview();
    ui.editor.set_markdown_preview(&path, preview);
    ui.markdown_button.set_label(if preview { "Editar MD" } else { "Preview MD" });
}

fn is_markdown(path: &std::path::Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn is_html(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "html" | "htm"))
}

pub fn create_checkpoint(ui: &Ui) {
    let Some(path) = ui.state.borrow().file.clone() else {
        show_message(ui, "Abra um arquivo antes de criar um checkpoint.");
        return;
    };
    let Some(root) = ui.state.borrow().root.clone() else {
        show_message(ui, "Abra um projeto antes de criar um checkpoint.");
        return;
    };
    save(ui);
    match project::save_checkpoint(&root) {
        Ok(()) => {
            let baseline = project::checkpoint_file(&root, &path);
            ui.editor.set_checkpoint(Some((path, baseline)));
        }
        Err(err) => show_message(ui, &format!("Não criou o checkpoint: {err}")),
    }
}

pub fn organize_code(ui: &Ui) {
    let file = ui.state.borrow().file.clone();
    let Some(file) = file else {
        show_message(ui, "Abra um arquivo antes de organizar o código.");
        return;
    };
    if is_markdown(&file) {
        return;
    }
    ui.editor.format_structure();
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

/// Salva o arquivo aberto e roda scripts/run.sh no terminal embutido.
pub fn execute(ui: &Ui) {
    save(ui);
    let Some(root) = ui.state.borrow().root.clone() else {
        show_message(ui, "Abra um projeto antes.");
        return;
    };
    if !root.join("scripts/run.sh").is_file() {
        show_message(ui, "scripts/run.sh não encontrado");
        return;
    }
    crate::terminal::run(ui, "./scripts/run.sh");
}

/// Ctrl+clique abre o script. O clique normal do Executar continua rodando.
pub fn open_script(ui: &Ui, name: &str) {
    let Some(root) = need_root(ui) else { return };
    let path = root.join("scripts").join(name);
    if !path.exists() {
        if let Some(parent) = path.parent() {
            if let Err(err) = std::fs::create_dir_all(parent).and_then(|_| std::fs::write(&path, "")) {
                show_message(ui, &format!("Não criou o script: {err}"));
                return;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(metadata) = std::fs::metadata(&path) {
                    let mut permissions = metadata.permissions();
                    permissions.set_mode(permissions.mode() | 0o111);
                    let _ = std::fs::set_permissions(&path, permissions);
                }
            }
        }
    }
    open_path(ui, &path);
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
        show_message(ui, "Script não encontrado");
        return;
    }
    save(ui);
    let _ = open_file(ui, path);
}

fn run_path(ui: &Ui, path: &std::path::Path) {
    let Some(root) = need_root(ui) else { return };
    save(ui);
    let Ok(rel) = path.strip_prefix(&root) else {
        show_message(ui, "Script fora do projeto.");
        return;
    };
    crate::terminal::run(ui, &format!("./{}", quote(&rel.display().to_string())));
}

fn need_root(ui: &Ui) -> Option<PathBuf> {
    let root = ui.state.borrow().root.clone();
    if root.is_none() {
        show_message(ui, "Abra um projeto antes.");
    }
    root
}

/// Salva e roda scripts/build.sh no terminal de tarefas.
pub fn compile(ui: &Ui) {
    save(ui);
    let Some(root) = need_root(ui) else { return };
    if !root.join("scripts/build.sh").is_file() {
        show_message(ui, "scripts/build.sh não encontrado");
        return;
    }
    crate::terminal::run_build(ui);
}



pub fn save(ui: &Ui) {
    let Some(path) = ui.state.borrow().file.clone() else {
        return;
    };
    if let Err(err) = ui.editor.save_to(&path) {
        show_message(ui, &format!("Não salvou: {err}"));
        return;
    }
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    ui.state.borrow_mut().file_mtime = mtime;
}

/// Autosave silencioso (sem alerta). Salva só se houver modificação.
pub fn autosave(ui: &Ui) {
    let (path, modified) = {
        let state = ui.state.borrow();
        (state.file.clone(), ui.editor.is_modified())
    };
    let Some(path) = path else { return };
    if !modified { return; }
    if ui.editor.save_to(&path).is_ok() {
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        ui.state.borrow_mut().file_mtime = mtime;
    }
}

/// Recarrega o arquivo se mudou no disco e não há edições locais pendentes.
pub fn reload_if_changed(ui: &Ui) {
    let (path, mtime, modified) = {
        let state = ui.state.borrow();
        (state.file.clone(), state.file_mtime, ui.editor.is_modified())
    };
    let Some(path) = path else { return };
    let disk_mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let changed = match (mtime, disk_mtime) {
        (Some(a), Some(b)) => b != a,
        (None, Some(_)) => true,
        _ => false,
    };
    if !changed { return; }
    if modified {
        // arquivo mudou no disco mas também há edições locais: não sobrescrever silenciosamente
        return;
    }
    if ui.editor.reload(&path).is_ok() {
        ui.state.borrow_mut().file_mtime = disk_mtime;
    }
}

/// Mostra uma mensagem simples no centro da janela.
pub fn show_message(ui: &Ui, text: &str) {
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_halign(Align::Center);
    let label = Label::new(Some(text));
    label.set_halign(Align::Center);
    label.set_wrap(true);
    label.set_justify(gtk4::Justification::Center);
    column.append(&label);
    column.append(&note_close(ui));
    crate::browser::show_center(ui, &column);
}

fn note_close(ui: &Ui) -> Button {
    let button = Button::with_label("Fechar");
    button.add_css_class("choice");
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        let ui = ui.clone();
        gtk4::glib::idle_add_local_once(move || crate::browser::hide_center(&ui));
    });
    button
}

/// Fecha o projeto atual e volta para a tela inicial.
pub fn close_project(ui: &Ui) {
    crate::project::forget_project();
    ui.markdown_button.set_visible(false);
    ui.organize_button.set_sensitive(true);
    let mut state = ui.state.borrow_mut();
    state.root = None;
    state.folder = None;
    state.file = None;
    state.favorites.clear();
    state.showing_favorites = false;
    drop(state);
    crate::bar::set_title(&ui.title, "FocusIDE");
    ui.stack.set_visible_child_name("welcome");
    if let Some(panel) = ui.browser.borrow().clone() {
        crate::browser::close(&panel);
    }
    crate::browser::hide_center(ui);
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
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
        Choice::Python => ask_name(host, ui, Kind::Python),
        Choice::JavaScript => ask_name(host, ui, Kind::JavaScript),
        Choice::Empty => ask_name(host, ui, Kind::Empty),
    }
}

fn open_choice(ui: &Ui) {
    pick_open(ui);
}

fn pick_open(ui: &Ui) {
    show_folder_picker(ui, PickMode::OpenProject);
}

#[derive(Clone)]
enum PickMode {
    OpenProject,
    CreateProject { name: String, kind: Kind },
}

fn show_folder_picker(ui: &Ui, mode: PickMode) {
    let start = default_pick_dir();
    show_picker_at(ui, &start, mode);
}

fn default_pick_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let projetos = home.join("Projetos");
    if projetos.is_dir() { projetos } else { home }
}

fn show_picker_at(ui: &Ui, dir: &std::path::Path, mode: PickMode) {
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_halign(Align::Fill);
    column.set_valign(Align::Start);
    column.set_width_request(420);
    let title = match &mode {
        PickMode::OpenProject => "Escolher pasta do projeto".to_string(),
        PickMode::CreateProject { name, .. } => format!("Onde criar \"{}\"", name),
    };
    let head = Label::new(Some(&title));
    head.set_halign(Align::Center);
    column.append(&head);
    let path_label = Label::new(Some(&dir.display().to_string()));
    path_label.set_halign(Align::Start);
    path_label.add_css_class("hint");
    path_label.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
    column.append(&path_label);

    let list = gtk4::Box::new(Orientation::Vertical, 4);
    let scroll = gtk4::ScrolledWindow::builder().child(&list).build();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_min_content_height(260);
    scroll.set_max_content_height(260);
    scroll.set_min_content_width(420);
    scroll.set_max_content_width(420);
    fill_picker_list(&list, ui, dir, mode.clone());
    column.append(&scroll);

    let actions = gtk4::Box::new(Orientation::Horizontal, 8);
    actions.set_halign(Align::Center);
    let up = choice_button("Voltar");
    let dir_up = dir.to_path_buf();
    let ui_up = ui.clone();
    let mode_up = mode.clone();
    up.connect_clicked(move |_| {
        let parent = dir_up.parent().map(PathBuf::from).unwrap_or_else(|| dir_up.clone());
        let ui = ui_up.clone();
        let mode = mode_up.clone();
        gtk4::glib::idle_add_local_once(move || show_picker_at(&ui, &parent, mode));
    });
    let cancel = choice_button("Cancelar");
    let ui_cancel = ui.clone();
    cancel.connect_clicked(move |_| hide_switch(&ui_cancel));
    let choose_label = match &mode { PickMode::OpenProject => "Abrir aqui", PickMode::CreateProject { .. } => "Criar aqui" };
    let choose = choice_button(choose_label);
    let ui_choose = ui.clone();
    let dir_choose = dir.to_path_buf();
    choose.connect_clicked(move |_| {
        let ui = ui_choose.clone();
        let dir = dir_choose.clone();
        let mode = mode.clone();
        gtk4::glib::idle_add_local_once(move || choose_folder(&ui, &dir, mode));
    });
    actions.append(&up);
    actions.append(&cancel);
    actions.append(&choose);
    column.append(&actions);
    crate::browser::show_center(ui, &column);
}

fn fill_picker_list(list: &gtk4::Box, ui: &Ui, dir: &std::path::Path, mode: PickMode) {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).map(|n| !n.starts_with('.')).unwrap_or(false))
        .collect();
    dirs.sort();
    for path in dirs {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("pasta").to_string();
        let button = Button::with_label(&format!("📁 {name}"));
        button.add_css_class("choice");
        button.set_halign(Align::Fill);
        if let Some(text) = button.child().and_downcast::<Label>() {
            text.set_xalign(0.0);
            text.set_halign(Align::Start);
            text.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        }
        let ui = ui.clone();
        let mode = mode.clone();
        button.connect_clicked(move |_| {
            let ui = ui.clone();
            let path = path.clone();
            let mode = mode.clone();
            gtk4::glib::idle_add_local_once(move || show_picker_at(&ui, &path, mode));
        });
        list.append(&button);
    }
    if list.first_child().is_none() {
        let empty = Label::new(Some("Sem pastas aqui."));
        empty.add_css_class("hint");
        list.append(&empty);
    }
}

fn choose_folder(ui: &Ui, dir: &std::path::Path, mode: PickMode) {
    match mode {
        PickMode::OpenProject => use_project(ui, dir.to_path_buf()),
        PickMode::CreateProject { name, kind } => match project::create(dir, &name, kind) {
            Ok(path) => use_project(ui, path),
            Err(err) => show_message(ui, &err.to_string()),
        },
    }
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

fn pick_parent(ui: &Ui, _error: &Label, name: String, kind: Kind) {
    show_folder_picker(ui, PickMode::CreateProject { name, kind });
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
