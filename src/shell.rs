//! Monta a barra, a tela inicial e o editor.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk::{Key, ModifierType};
use gtk4::gio::SimpleAction;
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
    bind_save(window, &ui);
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
        crate::actions::reload_if_changed(&ui);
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

fn bind_save(window: &ApplicationWindow, ui: &Ui) {
    let action = SimpleAction::new("save", None);
    let ui_save = ui.clone();
    action.connect_activate(move |_, _| actions::save(&ui_save));
    window.add_action(&action);
    let app = window.application().expect("aplicativo");
    app.set_accels_for_action("win.save", &["<primary>s"]);
    bind_key(ui);
}

fn bind_key(ui: &Ui) {
    let key = gtk4::EventControllerKey::new();
    let ui_key = ui.clone();
    key.connect_key_pressed(move |_, keyval, _, mods| save_key(keyval, mods, &ui_key));
    ui.editor.view.add_controller(key);
}

fn save_key(key: Key, mods: ModifierType, ui: &Ui) -> gtk4::glib::Propagation {
    let ctrl = mods.contains(ModifierType::CONTROL_MASK);
    if ctrl && (key == Key::s || key == Key::S) {
        actions::save(ui);
        return gtk4::glib::Propagation::Stop;
    }
    gtk4::glib::Propagation::Proceed
}
