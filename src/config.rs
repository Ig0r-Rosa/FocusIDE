//! Margens do editor. Fica em ~/.config/focuside/config.toml.

use std::path::PathBuf;

use gtk4::prelude::*;
use gtk4::{Button, Label, Orientation, SpinButton};

use crate::ui::Ui;

#[derive(Clone, Copy)]
pub struct Look {
    pub left: i32,
    pub right: i32,
    pub top_lines: i32,
}

impl Default for Look {
    fn default() -> Self {
        Self { left: 10, right: 10, top_lines: 2 }
    }
}

#[derive(Clone, Copy)]
enum Slot {
    Left,
    Right,
    Top,
}

pub fn load() -> Look {
    let Ok(text) = std::fs::read_to_string(path()) else {
        return Look::default();
    };
    let mut look = Look::default();
    for line in text.lines() {
        apply_line(&mut look, line);
    }
    look
}

pub fn open(ui: &Ui) {
    crate::browser::show_center(ui, &form(ui));
}

fn form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    let left = add_spin(&column, "Margem esquerda", look.left, 40);
    let right = add_spin(&column, "Margem direita", look.right, 40);
    let top = add_spin(&column, "Linhas no topo", look.top_lines, 12);
    bind(&left, ui, Slot::Left);
    bind(&right, ui, Slot::Right);
    bind(&top, ui, Slot::Top);
    column.append(&close_button(ui));
    column
}

fn add_spin(column: &gtk4::Box, title: &str, value: i32, max: i32) -> SpinButton {
    column.append(&Label::new(Some(title)));
    let spin = spin(value, max);
    column.append(&spin);
    spin
}

fn spin(value: i32, max: i32) -> SpinButton {
    let spin = SpinButton::with_range(0.0, max as f64, 1.0);
    spin.set_digits(0);
    spin.set_value(value as f64);
    spin
}

fn bind(spin: &SpinButton, ui: &Ui, slot: Slot) {
    let ui = ui.clone();
    spin.connect_value_changed(move |spin| store(&ui, slot, spin.value() as i32));
}

fn store(ui: &Ui, slot: Slot, value: i32) {
    let mut look = ui.editor.look();
    set_slot(&mut look, slot, value);
    let _ = save(&look);
    ui.editor.set_look(look);
}

fn set_slot(look: &mut Look, slot: Slot, value: i32) {
    match slot {
        Slot::Left => look.left = value,
        Slot::Right => look.right = value,
        Slot::Top => look.top_lines = value,
    }
}

fn close_button(ui: &Ui) -> Button {
    let button = Button::with_label("Fechar");
    button.add_css_class("choice");
    let ui = ui.clone();
    button.connect_clicked(move |_| hide(&ui));
    button
}

fn hide(ui: &Ui) {
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || crate::browser::hide_center(&ui));
}

fn apply_line(look: &mut Look, line: &str) {
    let Some((key, value)) = line.split_once('=') else { return };
    let Ok(n) = value.trim().parse::<i32>() else { return };
    match key.trim() {
        "left" => look.left = n.clamp(0, 40),
        "right" => look.right = n.clamp(0, 40),
        "top" => look.top_lines = n.clamp(0, 12),
        _ => {}
    }
}

fn save(look: &Look) -> std::io::Result<()> {
    let file = path();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = format!("left = {}\nright = {}\ntop = {}\n", look.left, look.right, look.top_lines);
    std::fs::write(file, text)
}

fn path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    home.unwrap_or_else(|| PathBuf::from(".")).join(".config/focuside/config.toml")
}
