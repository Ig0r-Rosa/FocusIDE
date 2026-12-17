//! Configurações do editor. Fica em ~/.config/focuside/config.toml.

use std::path::PathBuf;

use gtk4::prelude::*;
use gtk4::{Button, DropDown, Label, Orientation, SpinButton, StringList};

use crate::ui::Ui;

const BASE_COLOR_OPTIONS: [(&str, &str); 3] = [
    ("Preto total", "#000000"),
    ("Azul padrão", "#181825"),
    ("Bordô forte", "#26000b"),
];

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
            base_font: 22,
            font_step: 2,
            min_font: 12,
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
    Shortcuts,
}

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
    column.add_css_class("settings-panel");
    column.set_width_request(260);
    let title = section_title("Configurações");
    title.add_css_class("settings-title");
    column.append(&title);
    let subtitle = Label::new(Some("Personalize sua área de edição"));
    subtitle.add_css_class("settings-subtitle");
    column.append(&subtitle);
    column.append(&menu_button(ui, "Espaçamento", Page::Spacing));
    column.append(&menu_button(ui, "Cor", Page::Color));
    column.append(&menu_button(ui, "Fonte", Page::Font));
    column.append(&menu_button(ui, "Atalhos", Page::Shortcuts));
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
            Page::Shortcuts => shortcuts_form(&ui),
        };
        crate::browser::show_center(&ui, &body);
    });
}

fn spacing_form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(340);
    column.add_css_class("settings-panel");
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
    let look = ui.editor.look();
    let terminal_layout = look.left == 5 && look.right == 35;
    let label = if terminal_layout {
        "Voltar para o padrão"
    } else {
        "Calibrar para terminal"
    };
    let button = Button::with_label(label);
    button.add_css_class("choice");
    button.set_tooltip_text(Some(if terminal_layout {
        "Restaurar margens esquerda e direita para 10 / 10"
    } else {
        "Ajustar margens para 5 / 35 e deixar espaço para o terminal"
    }));
    let ui = ui.clone();
    button.connect_clicked(move |_| {
        let terminal_layout = {
            let look = ui.editor.look();
            look.left == 5 && look.right == 35
        };
        update(&ui, |look| {
            if terminal_layout {
                look.left = 10;
                look.right = 10;
            } else {
                look.left = 5;
                look.right = 35;
            }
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
    column.add_css_class("settings-panel");
    column.append(&section_title("Cor"));
    column.append(&setting_row("Cor da IDE", &base_color_swatches(ui, &look.base_color)));
    column.append(&back_button(ui));
    column
}

fn font_form(ui: &Ui) -> gtk4::Box {
    let look = ui.editor.look();
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_width_request(340);
    column.add_css_class("settings-panel");
    column.append(&section_title("Fonte"));
    let font_section = setting_row("Família da fonte", &font_dropdown(ui, &look.font_family));
    column.append(&font_section);

    let hier = gtk4::CheckButton::with_label("Fonte por hierarquia (maior no topo, menor dentro)");
    hier.set_active(look.hierarchy);
    hier.add_css_class("hierarchy-toggle");
    column.append(&hier);
    let base_font = add_spin(&column, "Tamanho base (px)", look.base_font, 40);
    let font_step = add_spin(&column, "Diferença por nível (px)", look.font_step, 6);
    let min_font = add_spin(&column, "Tamanho mínimo (px)", look.min_font, 40);
    bind_spin(&base_font, ui, Slot::BaseFont);
    bind_spin(&font_step, ui, Slot::FontStep);
    bind_spin(&min_font, ui, Slot::MinFont);
    font_step.set_sensitive(look.hierarchy);
    min_font.set_sensitive(look.hierarchy);
    bind_hierarchy(&hier, ui, &font_step, &min_font);
    column.append(&back_button(ui));
    column
}

fn shortcuts_form(ui: &Ui) -> gtk4::Box {
    let column = gtk4::Box::new(Orientation::Vertical, 6);
    column.set_width_request(380);
    column.add_css_class("settings-panel");
    column.append(&section_title("Atalhos"));
    column.append(&Label::new(Some("Clique em um campo e pressione a combinação desejada.")));
    for (name, default) in [
        ("Executar", "Ctrl+r"), ("Compilar", "Ctrl+b"),
        ("Projeto", "Ctrl+p"), ("Recentes", "Ctrl+e"),
        ("Checkpoint", "Ctrl+t"), ("Terminal", "Ctrl+`"),
        ("Organizar código", "Ctrl+o"),
        ("Aumentar fonte", "Ctrl+="), ("Diminuir fonte", "Ctrl+-"),
        ("Scripts", "Ctrl+s"), ("Configurações", "Ctrl+w"),
        ("Sair do projeto", "Ctrl+Shift+p"),
    ] {
        let row = gtk4::Box::new(Orientation::Horizontal, 8);
        let label = Label::new(Some(name));
        label.set_hexpand(true);
        label.set_halign(gtk4::Align::Start);
        let entry = gtk4::Entry::new();
        entry.set_width_chars(16);
        entry.set_text(shortcut_value(name).as_deref().unwrap_or(default));
        entry.set_editable(false);
        entry.set_tooltip_text(Some("Clique e pressione um atalho"));
        let name = name.to_string();
        let entry_key = entry.clone();
        let key = gtk4::EventControllerKey::new();
        key.connect_key_pressed(move |_, keyval, _, mods| {
            let mut parts = Vec::new();
            if mods.contains(gtk4::gdk::ModifierType::CONTROL_MASK) { parts.push("Ctrl"); }
            if mods.contains(gtk4::gdk::ModifierType::SHIFT_MASK) { parts.push("Shift"); }
            if mods.contains(gtk4::gdk::ModifierType::ALT_MASK) { parts.push("Alt"); }
            let key_name = keyval.name();
            parts.push(key_name.as_deref().unwrap_or(" tecla "));
            let text = parts.join("+");
            entry_key.set_text(&text);
            store_shortcut(&name, &text);
            gtk4::glib::Propagation::Stop
        });
        entry.add_controller(key);
        row.append(&label);
        row.append(&entry);
        column.append(&row);
    }
    column.append(&back_button(ui));
    column
}

pub fn adjust_font_size(ui: &Ui, amount: i32) {
    update(ui, |look| look.base_font = (look.base_font + amount).clamp(10, 40));
}

fn shortcut_value(name: &str) -> Option<String> {
    let text = std::fs::read_to_string(shortcuts_path()).ok()?;
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == name).then(|| value.trim().to_string())
    })
}

fn store_shortcut(name: &str, value: &str) {
    let path = shortcuts_path();
    let mut values = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = values.lines().filter(|line| {
        line.split_once('=').map(|(key, _)| key.trim() != name).unwrap_or(true)
    }).map(str::to_string).collect();
    lines.push(format!("{name} = {value}"));
    values = lines.join("\n");
    if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
    let _ = std::fs::write(path, values);
}

fn shortcuts_path() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
        .join(".config/focuside/shortcuts.conf")
}

pub fn shortcut(name: &str, default: &str) -> String {
    shortcut_value(name).unwrap_or_else(|| default.to_string())
}

fn section_title(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_halign(gtk4::Align::Center);
    label.add_css_class("settings-title");
    label
}

fn add_spin(column: &gtk4::Box, title: &str, value: i32, max: i32) -> SpinButton {
    let spin = spin(value, max);
    column.append(&setting_row(title, &spin));
    spin
}

fn setting_row(title: &str, control: &impl IsA<gtk4::Widget>) -> gtk4::Box {
    let row = gtk4::Box::new(Orientation::Horizontal, 10);
    row.add_css_class("setting-row");
    let label = Label::new(Some(title));
    label.set_halign(gtk4::Align::Start);
    label.set_hexpand(true);
    row.append(&label);
    row.append(control);
    row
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

fn bind_hierarchy(check: &gtk4::CheckButton, ui: &Ui, step: &SpinButton, min: &SpinButton) {
    let ui = ui.clone();
    let step = step.clone();
    let min = min.clone();
    check.connect_toggled(move |check| {
        let enabled = check.is_active();
        step.set_sensitive(enabled);
        min.set_sensitive(enabled);
        update(&ui, |look| look.hierarchy = enabled);
    });
}

fn base_color_swatches(ui: &Ui, current: &str) -> gtk4::Box {
    let selected = BASE_COLOR_OPTIONS
        .iter()
        .position(|(_, color)| *color == current)
        .unwrap_or(1);
    let row = gtk4::Box::new(Orientation::Horizontal, 8);
    let buttons: Vec<gtk4::ToggleButton> = BASE_COLOR_OPTIONS
        .iter()
        .enumerate()
        .map(|(index, (label, _))| {
            let button = gtk4::ToggleButton::with_label(if index == selected { "✓" } else { "" });
            button.set_tooltip_text(Some(label));
            button.set_size_request(54, 38);
            button.add_css_class("color-choice");
            button.add_css_class(match index {
                0 => "color-choice-black",
                1 => "color-choice-blue",
                _ => "color-choice-burgundy",
            });
            if index > 0 {
                button.set_group(Some(&row.first_child().and_downcast::<gtk4::ToggleButton>().unwrap()));
            }
            button.set_active(index == selected);
            row.append(&button);
            button
        })
        .collect();
    for (index, button) in buttons.iter().enumerate() {
        let ui = ui.clone();
        let buttons = buttons.clone();
        button.connect_toggled(move |button| {
            if !button.is_active() { return; }
            for (other_index, other) in buttons.iter().enumerate() {
                other.set_label(if other_index == index { "✓" } else { "" });
            }
            let color = BASE_COLOR_OPTIONS[index].1.to_string();
            update(&ui, |look| look.base_color = color.clone());
        });
    }
    row
}

fn font_dropdown(ui: &Ui, current: &str) -> DropDown {
    let mut names: Vec<String> = ui
        .editor
        .view
        .create_pango_context()
        .list_families()
        .into_iter()
        .filter(|family| family.is_monospace())
        .map(|family| family.name().to_string())
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    if !names.iter().any(|name| name == current) {
        names.insert(0, current.to_string());
    }
    if names.is_empty() {
        names.push("Monospace".into());
    }
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let list = StringList::new(&refs);
    let drop = DropDown::new(Some(list), gtk4::Expression::NONE);
    let selected = names.iter().position(|font| font == current).unwrap_or(0) as u32;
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
    ui.editor.refresh_markdown_preview();
}

fn normalize(look: &mut Look) {
    look.left = look.left.clamp(0, 40);
    look.right = look.right.clamp(0, 40);
    look.top_lines = look.top_lines.clamp(0, 12);
    look.bottom_lines = look.bottom_lines.clamp(0, 12);
    look.base_font = look.base_font.clamp(10, 40);
    look.font_step = look.font_step.clamp(0, 6);
    look.min_font = look.min_font.clamp(8, look.base_font);
    if !BASE_COLOR_OPTIONS.iter().any(|(_, color)| *color == look.base_color) {
        look.base_color = BASE_COLOR_OPTIONS[1].1.into();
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

