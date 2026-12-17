//! Monta a barra, a tela inicial e o editor.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk::ModifierType;
use gtk4::prelude::*;
use gtk4::{ApplicationWindow, Box, Orientation, Stack};

use crate::actions;
use crate::bar;
use crate::browser;
use crate::editor;
use crate::state::State;
use crate::ui::Ui;
use crate::welcome;

pub fn mount(window: &ApplicationWindow) -> Box {
    let bar = bar::build();
    let ui = build_ui(window, &bar);
    let body = browser::layer(&ui.stack, &bar.project, &ui);
    bind_config(&bar, &ui);
    bind_recent(&bar, &ui);
    bind_organize(&bar, &ui);
    bind_checkpoint(&bar, &ui);
    bind_tools(&bar, &ui);
    bind_markdown(&bar, &ui);
    bind_shortcuts(window, &bar, &ui);
    if let Some(app) = window.application() {
        let open_project = gtk4::gio::SimpleAction::new(
            "open-project",
            Some(&String::static_variant_type()),
        );
        let ui_project = ui.clone();
        open_project.connect_activate(move |_, value| {
            let Some(path) = value.and_then(|value| value.get::<String>()) else { return };
            let path = std::path::PathBuf::from(path);
            if path.is_dir() {
                actions::use_project(&ui_project, path);
            }
        });
        app.add_action(&open_project);
    }
    let ui_close = ui.clone();
    window.connect_close_request(move |_| {
        crate::terminal::shutdown(&ui_close);
        gtk4::glib::Propagation::Proceed
    });
    start_autosync(&ui);
    restore_last(&ui);
    column(&bar.widget, &body)
}

fn restore_last(ui: &Ui) {
    let Some(path) = crate::project::last_project() else { return };
    crate::actions::use_project(ui, path);
}

fn start_autosync(ui: &Ui) {
    let ui = ui.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
        crate::actions::autosave(&ui);
        if !browser::popup_is_open(&ui) {
            crate::actions::reload_if_changed(&ui);
        }
        gtk4::glib::ControlFlow::Continue
    });
}

fn build_ui(_window: &ApplicationWindow, bar: &bar::Bar) -> Ui {
    let editor = editor::build();
    let stack = Stack::new();
    let ui = Ui {
        state: Rc::new(RefCell::new(State::default())),
        editor: editor.clone(),
        stack: stack.clone(),
        title: bar.title.clone(),
        browser: Rc::new(RefCell::new(None)),
        recent: Rc::new(RefCell::new(None)),
        recent_modified: Rc::new(Cell::new(false)),
        markdown_button: bar.markdown.clone(),
        organize_button: bar.organize.clone(),
        term_shell: Rc::new(RefCell::new(None)),
        term_task: Rc::new(RefCell::new(None)),
    };
    stack.add_named(&welcome::page(&ui), Some("welcome"));
    stack.add_named(&welcome::blank(), Some("blank"));
    stack.add_named(&editor.widget, Some("editor"));
    stack.set_visible_child_name("welcome");
    stack.set_vexpand(true);
    ui
}

fn column(bar: &impl IsA<gtk4::Widget>, body: &impl IsA<gtk4::Widget>) -> Box {
    let root = Box::new(Orientation::Vertical, 0);
    root.append(bar);
    root.append(body);
    root
}

fn bind_config(bar: &bar::Bar, ui: &Ui) {
    let ui = ui.clone();
    bar.config.connect_clicked(move |_| crate::config::open(&ui));
}

fn bind_recent(bar: &bar::Bar, ui: &Ui) {
    let ui = ui.clone();
    bar.recent.connect_clicked(move |_| browser::toggle_recent(&ui));
}

fn bind_organize(bar: &bar::Bar, ui: &Ui) {
    let ui = ui.clone();
    bar.organize.connect_clicked(move |_| actions::organize_code(&ui));
}

fn bind_checkpoint(bar: &bar::Bar, ui: &Ui) {
    let ui = ui.clone();
    bar.checkpoint.connect_clicked(move |_| actions::create_checkpoint(&ui));
}

fn bind_markdown(bar: &bar::Bar, ui: &Ui) {
    let ui = ui.clone();
    bar.markdown.connect_clicked(move |_| actions::toggle_markdown(&ui));
}

fn bind_tools(bar: &bar::Bar, ui: &Ui) {
    let run = Rc::new(Cell::new(false));
    let build = Rc::new(Cell::new(false));
    on_click(&bar.run, ui, &run, actions::execute);
    bind_edit(&bar.run, ui, "run.sh", &run);
    on_click(&bar.compile, ui, &build, actions::compile);
    bind_edit(&bar.compile, ui, "build.sh", &build);
    on_shell(&bar.terminal, ui);
    bind_menu(&bar.scripts, ui);
}

fn on_shell(button: &gtk4::Button, ui: &Ui) {
    let ui = ui.clone();
    button.connect_clicked(move |_| crate::terminal::toggle_shell(&ui));
}

fn on_click(button: &gtk4::Button, ui: &Ui, editing: &Rc<Cell<bool>>, run: fn(&Ui)) {
    let ui = ui.clone();
    let editing = editing.clone();
    button.connect_clicked(move |_| {
        if !editing.get() {
            run(&ui);
        }
    });
}

fn bind_edit(button: &gtk4::Button, ui: &Ui, script: &str, editing: &Rc<Cell<bool>>) {
    let click = gtk4::GestureClick::new();
    click.set_button(gtk4::gdk::BUTTON_PRIMARY);
    click.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let ui = ui.clone();
    let script = script.to_string();
    let editing = editing.clone();
    click.connect_pressed(move |gesture, _, _, _| open_if_ctrl(gesture, &ui, &script, &editing));
    button.add_controller(click);
}

fn open_if_ctrl(gesture: &gtk4::GestureClick, ui: &Ui, script: &str, editing: &Cell<bool>) {
    let ctrl = gesture.current_event_state().contains(gtk4::gdk::ModifierType::CONTROL_MASK);
    editing.set(ctrl);
    if !ctrl {
        return;
    }
    gesture.set_state(gtk4::EventSequenceState::Claimed);
    actions::open_script(ui, script);
}

fn bind_menu(menu: &gtk4::MenuButton, ui: &Ui) {
    let ui = ui.clone();
    menu.connect_notify_local(Some("active"), move |menu, _| {
        if menu.is_active() {
            actions::show_scripts(menu, &ui);
        }
    });
}

fn bind_shortcuts(window: &ApplicationWindow, bar: &bar::Bar, ui: &Ui) {
    let controller = gtk4::EventControllerKey::new();
    let ui = ui.clone();
    let recent = bar.recent.clone();
    let project = bar.project.clone();
    let config = bar.config.clone();
    let terminal = bar.terminal.clone();
    let scripts = bar.scripts.clone();
    let compile = bar.compile.clone();
    let run = bar.run.clone();
    let checkpoint = bar.checkpoint.clone();
    let organize = bar.organize.clone();
    let scripts_escape = bar.scripts.clone();
    controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
    controller.connect_key_pressed(move |_, key, _, mods| {
        if key == gtk4::gdk::Key::Escape {
            let mut closed = false;
            if let Some(panel) = ui.browser.borrow().clone() {
                if panel.is_visible() {
                    browser::close(&panel);
                    closed = true;
                }
            }
            if let Some(panel) = ui.recent.borrow().clone() {
                if panel.is_visible() {
                    browser::toggle_recent(&ui);
                    closed = true;
                }
            }
            if browser::center_is_visible(&ui) {
                browser::hide_center(&ui);
                closed = true;
            }
            if scripts_escape.is_active() {
                scripts_escape.set_active(false);
                closed = true;
            }
            if closed { return gtk4::glib::Propagation::Stop; }
        }
        let ctrl = mods.contains(ModifierType::CONTROL_MASK);
        let shift = mods.contains(ModifierType::SHIFT_MASK);
        let alt = mods.contains(ModifierType::ALT_MASK);
        if !ctrl { return gtk4::glib::Propagation::Proceed; }
        let key_name = key.name().unwrap_or_default().to_string().to_lowercase();
        if key_name.chars().count() == 1 && key_name.as_bytes()[0].is_ascii_digit() {
            if shift {
                return gtk4::glib::Propagation::Proceed;
            }
            let index = key_name.parse::<usize>().unwrap_or(0);
            if !(1..=9).contains(&index) {
                return gtk4::glib::Propagation::Proceed;
            }
            let root = { ui.state.borrow().root.clone() };
            if let Some(root) = root {
                let path = if alt {
                    crate::project::recently_modified_files(&root).get(index - 1).cloned()
                } else {
                    crate::project::recent_files(&root).get(index - 1).cloned()
                };
                if let Some(path) = path {
                    if path.is_file() {
                        actions::open_file(&ui, &path);
                    }
                }
            }
            return gtk4::glib::Propagation::Stop;
        }
        if key_name == "m" {
            actions::toggle_markdown(&ui);
            return gtk4::glib::Propagation::Stop;
        }
        let names = [
            ("Executar", "Ctrl+r"), ("Compilar", "Ctrl+b"), ("Projeto", "Ctrl+p"),
            ("Recentes", "Ctrl+e"), ("Checkpoint", "Ctrl+t"), ("Terminal", "Ctrl+grave"),
            ("Organizar código", "Ctrl+o"),
            ("Aumentar fonte", "Ctrl+equal"), ("Diminuir fonte", "Ctrl+minus"),
            ("Scripts", "Ctrl+s"), ("Configurações", "Ctrl+w"),
            ("Sair do projeto", "Ctrl+Shift+p"),
        ];
        let actual = format!("Ctrl+{}{}", if shift { "Shift+" } else { "" }, key_name);
        let matches = |name: &str, default: &str| crate::config::shortcut(name, default).eq_ignore_ascii_case(&actual);
        if matches("Executar", names[0].1) { run.emit_clicked(); }
        else if matches("Compilar", names[1].1) { compile.emit_clicked(); }
        else if matches("Projeto", names[2].1) { project.emit_clicked(); }
        else if matches("Recentes", names[3].1) { recent.emit_clicked(); }
        else if matches("Checkpoint", names[4].1) { checkpoint.emit_clicked(); }
        else if matches("Terminal", names[5].1) { terminal.emit_clicked(); }
        else if matches("Organizar código", names[6].1) { organize.emit_clicked(); }
        else if matches("Aumentar fonte", names[7].1) { crate::config::adjust_font_size(&ui, 1); }
        else if matches("Diminuir fonte", names[8].1) { crate::config::adjust_font_size(&ui, -1); }
        else if matches("Scripts", names[9].1) { scripts.set_active(!scripts.is_active()); }
        else if matches("Configurações", names[10].1) { config.emit_clicked(); }
        else if matches("Sair do projeto", names[11].1) { actions::close_project(&ui); }
        else { return gtk4::glib::Propagation::Proceed; }
        gtk4::glib::Propagation::Stop
    });
    window.add_controller(controller);
}

