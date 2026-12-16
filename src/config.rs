//! Configurações do editor. Fica em ~/.config/focuside/config.toml.

use std::path::PathBuf;

use gtk4::prelude::*;
use gtk4::{Button, ColorDialog, ColorDialogButton, DropDown, Label, Orientation, SpinButton, StringList};

use crate::ui::Ui;

#[derive(Clone)]
pub struct Look {
    pub left: i32,
    pub right: i32,
    pub top_lines: i32,
    pub bottom_lines: i32,
    pub base_color: String,
    pub font_family: String,
    pub hierarchy: bool,
    pub base_font: i32,
    pub font_step: i32,
    pub min_font: i32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            left: 10,
            right: 10,
            top_lines: 2,
            bottom_lines: 2,
            base_color: "#181825".into(),
            font_family: "Monospace".into(),
            hierarchy: true,
            base_font: 16,
            font_step: 1,
            min_font: 11,
        }
    }
}

#[derive(Clone, Copy)]
enum Slot {
    Left,
    Right,
    Top,
    Bottom,
    BaseFont,
    FontStep,
    MinFont,
}

#[derive(Clone, Copy)]
enum Page {
    Spacing,
    Color,
    Font,
}

const FONTS: &[&str] = &[
    "Monospace",
    "JetBrains Mono",
    "Fira Code",
    "Fira Mono",
    "Source Code Pro",
    "Ubuntu Mono",
    "DejaVu Sans Mono",
    "Cascadia Mono",
    "Hack",
    "Iosevka",
    "Noto Sans Mono",
];

pub fn load() -> Look {
    let Ok(text) = std::fs::read_to_string(path()) else {
        return Look::default();
    };
    let mut look = Look::default();
    for line in text.lines() {
        apply_line(&mut look, line);
    }
    normalize(&mut look);
    look
}

pub fn open(ui: &Ui) {
    show_main(ui);
}

fn show_main(ui: &Ui) {
    crate::browser::show_center(ui, &main_menu(ui));
}

fn main_menu(ui: &Ui) -> gtk4::Box {
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(260);
    let title = Label::new(Some("Configurações"));
    title.set_halign(gtk4::Align::Center);
    column.append(&title);
    column.append(&menu_button(ui, "Espaçamento", Page::Spacing));
    column.append(&menu_button(ui, "Cor", Page::Color));
    column.append(&menu_button(ui, "Fonte", Page::Font));
    column.append(&defaults_button(ui));
    column.append(&close_button(ui));
    column
}

fn menu_button(ui: &Ui, label: &str, page: Page) -> Button {
    let button = Button::with_label(label);
    button.add_css_class("choice");
    let ui = ui.clone();
    button.connect_clicked(move |_| show_page(&ui, page));
    button
}

fn show_page(ui: &Ui, page: Page) {
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || {
        let body = match page {
            Page::Spacing => spacing_form(&ui),
            Page::Color => color_form(&ui),
            Page::Font => font_form(&ui),
        };
        crate::browser::show_center(&ui, &body);
    });
}

fn spacing_form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(340);
    column.append(&section_title("Espaçamento"));
    let left = add_spin(&column, "Margem esquerda", look.left, 40);
    let right = add_spin(&column, "Margem direita", look.right, 40);
    column.append(&terminal_preset_button(ui));
    let top = add_spin(&column, "Linhas no topo", look.top_lines, 12);
    let bottom = add_spin(&column, "Linhas no final", look.bottom_lines, 12);
    bind_spin(&left, ui, Slot::Left);
    bind_spin(&right, ui, Slot::Right);
    bind_spin(&top, ui, Slot::Top);
    bind_spin(&bottom, ui, Slot::Bottom);
    column.append(&back_button(ui));
    column
}

fn terminal_preset_button(ui: &Ui) -> Button {
    let button = Button::with_label("Calibrar para terminal (5 / 35)");
    button.add_css_class("choice");
    button.set_tooltip_text(Some("Margem esquerda 5 e direita 35 para caber o terminal ao lado"));
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        update(&ui, |look| {
            look.left = 5;
            look.right = 35;
        });
        let ui = ui.clone();
        gtk4::glib::idle_add_local_once(move || show_page(&ui, Page::Spacing));
    });
    button
}

fn color_form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(340);
    column.append(&section_title("Cor"));
    column.append(&Label::new(Some("Cor da IDE")));
    column.append(&color_button(ui, &look.base_color));
    column.append(&back_button(ui));
    column
}

fn font_form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(340);
    column.append(&section_title("Fonte"));
    column.append(&Label::new(Some("Fonte")));
    column.append(&font_dropdown(ui, &look.font_family));

    let hier = gtk4::CheckButton::with_label("Fonte por hierarquia (maior no topo, menor dentro)");
    hier.set_active(look.hierarchy);
    column.append(&hier);
    let base_font = add_spin(&column, "Tamanho base (px)", look.base_font, 40);
    let font_step = add_spin(&column, "Diferença por nível (px)", look.font_step, 6);
    let min_font = add_spin(&column, "Tamanho mínimo (px)", look.min_font, 40);
    bind_spin(&base_font, ui, Slot::BaseFont);
    bind_spin(&font_step, ui, Slot::FontStep);
    bind_spin(&min_font, ui, Slot::MinFont);
    bind_hierarchy(&hier, ui);
    column.append(&back_button(ui));
    column
}

fn section_title(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_halign(gtk4::Align::Center);
    label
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

fn bind_spin(spin: &SpinButton, ui: &Ui, slot: Slot) {
    let ui = ui.clone();
    spin.connect_value_changed(move |spin| update(&ui, |look| set_slot(look, slot, spin.value() as i32)));
}

fn bind_hierarchy(check: &gtk4::CheckButton, ui: &Ui) {
    let ui = ui.clone();
    check.connect_toggled(move |check| update(&ui, |look| look.hierarchy = check.is_active()));
}

fn color_button(ui: &Ui, current: &str) -> ColorDialogButton {
    let dialog = ColorDialog::builder().title("Cor da IDE").modal(true).build();
    let button = ColorDialogButton::new(Some(dialog));
    button.set_rgba(&parse_color(current));
    let ui = ui.clone();
    button.connect_rgba_notify(move |button| {
        let hex = to_hex(button.rgba());
        update(&ui, |look| look.base_color = hex.clone());
    });
    button
}

fn font_dropdown(ui: &Ui, current: &str) -> DropDown {
    let names: Vec<&str> = FONTS.to_vec();
    let list = StringList::new(&names);
    let drop = DropDown::new(Some(list), gtk4::Expression::NONE);
    let selected = FONTS.iter().position(|f| *f == current).unwrap_or(0) as u32;
    drop.set_selected(selected);
    let ui = ui.clone();
    drop.connect_selected_notify(move |drop| {
        let Some(item) = drop.selected_item().and_downcast::<gtk4::StringObject>() else { return };
        let name = item.string().to_string();
        update(&ui, |look| look.font_family = name.clone());
    });
    drop
}

fn update(ui: &Ui, f: impl FnOnce(&mut Look)) {
    let mut look = ui.editor.look();
    f(&mut look);
    normalize(&mut look);
    let _ = save(&look);
    ui.editor.set_look(look.clone());
    crate::editor::apply_look(ui, &look);
}

fn normalize(look: &mut Look) {
    look.left = look.left.clamp(0, 40);
    look.right = look.right.clamp(0, 40);
    look.top_lines = look.top_lines.clamp(0, 12);
    look.bottom_lines = look.bottom_lines.clamp(0, 12);
    look.base_font = look.base_font.clamp(10, 40);
    look.font_step = look.font_step.clamp(0, 6);
    look.min_font = look.min_font.clamp(8, look.base_font);
    if !safe_hex(&look.base_color) {
        look.base_color = "#181825".into();
    }
    if look.font_family.trim().is_empty() {
        look.font_family = "Monospace".into();
    }
}

fn set_slot(look: &mut Look, slot: Slot, value: i32) {
    match slot {
        Slot::Left => look.left = value,
        Slot::Right => look.right = value,
        Slot::Top => look.top_lines = value,
        Slot::Bottom => look.bottom_lines = value,
        Slot::BaseFont => look.base_font = value,
        Slot::FontStep => look.font_step = value,
        Slot::MinFont => look.min_font = value,
    }
}

fn defaults_button(ui: &Ui) -> Button {
    let button = Button::with_label("Voltar ao padrão");
    button.add_css_class("choice");
    button.set_tooltip_text(Some("Restaura todas as configurações padrão"));
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        update(&ui, |look| *look = Look::default());
        let ui = ui.clone();
        gtk4::glib::idle_add_local_once(move || show_main(&ui));
    });
    button
}

fn back_button(ui: &Ui) -> Button {
    let button = Button::with_label("Voltar");
    button.add_css_class("choice");
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        let ui = ui.clone();
        gtk4::glib::idle_add_local_once(move || show_main(&ui));
    });
    button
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
    let key = key.trim();
    let value = value.trim();
    match key {
        "left" => if let Ok(n) = value.parse::<i32>() { look.left = n; }
        "right" => if let Ok(n) = value.parse::<i32>() { look.right = n; }
        "top" => if let Ok(n) = value.parse::<i32>() { look.top_lines = n; }
        "bottom" => if let Ok(n) = value.parse::<i32>() { look.bottom_lines = n; }
        "base_color" => look.base_color = value.to_string(),
        "font_family" => look.font_family = value.to_string(),
        "hierarchy" => look.hierarchy = value == "true" || value == "1",
        "base_font" => if let Ok(n) = value.parse::<i32>() { look.base_font = n; }
        "font_step" => if let Ok(n) = value.parse::<i32>() { look.font_step = n; }
        "min_font" => if let Ok(n) = value.parse::<i32>() { look.min_font = n; }
        _ => {}
    }
}

fn save(look: &Look) -> std::io::Result<()> {
    let file = path();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = format!(
        "left = {}\nright = {}\ntop = {}\nbottom = {}\nbase_color = {}\nfont_family = {}\nhierarchy = {}\nbase_font = {}\nfont_step = {}\nmin_font = {}\n",
        look.left, look.right, look.top_lines, look.bottom_lines,
        look.base_color, look.font_family, look.hierarchy,
        look.base_font, look.font_step, look.min_font
    );
    std::fs::write(file, text)
}

fn path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    home.unwrap_or_else(|| PathBuf::from(".")).join(".config/focuside/config.toml")
}

fn parse_color(hex: &str) -> gtk4::gdk::RGBA {
    gtk4::gdk::RGBA::parse(hex).unwrap_or_else(|_| gtk4::gdk::RGBA::new(0.11, 0.11, 0.13, 1.0))
}

fn to_hex(rgba: gtk4::gdk::RGBA) -> String {
    let r = (rgba.red() * 255.0).round() as u8;
    let g = (rgba.green() * 255.0).round() as u8;
    let b = (rgba.blue() * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn safe_hex(color: &str) -> bool {
    let bytes = color.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|c| c.is_ascii_hexdigit())
}
