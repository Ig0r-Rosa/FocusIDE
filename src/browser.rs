//! Grade de arquivos da pasta atual, com favoritos na frente.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use gtk4::glib::{ControlFlow, object::ObjectExt};
use gtk4::prelude::*;
use gtk4::{Align, Button, FlowBox, Label, Orientation, Overlay, ScrolledWindow, Stack};

const CATCHER: &str = "browser-catcher";
const CARD: &str = "center-card";

use crate::actions;
use crate::project;
use crate::state::State;
use crate::ui::Ui;

struct Item {
    path: PathBuf,
    name: String,
    folder: bool,
    favorite: bool,
    favorites_dir: bool,
}

const TILE_W: i32 = 98;
const TILE_H: i32 = 74;
const GAP: i32 = 8;
const SCROLL_W: i32 = 24;

/// Painel fixo dentro da janela, canto superior esquerdo, abaixo da barra.
pub fn layer(stack: &Stack, button: &Button, ui: &Ui) -> Overlay {
    let overlay = Overlay::new();
    overlay.set_child(Some(stack));
    let panel = panel_box();
    let catcher = catcher_layer(&panel);
    let card = center_box();
    remember_catcher(&panel, &catcher);
    remember_card(&panel, &card);
    overlay.add_overlay(&catcher);
    overlay.add_overlay(&panel);
    crate::terminal::mount(&overlay, ui);
    overlay.add_overlay(&card);
    *ui.browser.borrow_mut() = Some(panel.clone());
    let ui_btn = ui.clone();
    let panel_btn = panel.clone();
    button.connect_clicked(move |_| toggle(&panel_btn, &ui_btn));
    overlay
}

pub fn close(panel: &gtk4::Box) {
    set_open(panel, false);
}

/// Caixa no centro da janela. A grade de pastas continua aberta.
pub fn show_center(ui: &Ui, body: &impl IsA<gtk4::Widget>) {
    let Some(panel) = ui.browser.borrow().clone() else { return };
    show_card(&panel, body);
}

pub fn hide_center(ui: &Ui) {
    let Some(panel) = ui.browser.borrow().clone() else { return };
    hide_card(&panel);
}

fn panel_box() -> gtk4::Box {
    let panel = gtk4::Box::new(Orientation::Vertical, 0);
    panel.add_css_class("browser");
    panel.set_halign(Align::Start);
    panel.set_valign(Align::Start);
    panel.set_visible(false);
    panel.set_margin_top(8);
    panel.set_margin_start(8);
    panel.set_margin_bottom(8);
    panel.set_width_request(panel_width());
    panel
}

fn panel_width() -> i32 {
    grid_width() + 16
}

fn catcher_layer(panel: &gtk4::Box) -> gtk4::Box {
    let layer = gtk4::Box::new(Orientation::Horizontal, 0);
    layer.set_hexpand(true);
    layer.set_vexpand(true);
    layer.set_halign(Align::Fill);
    layer.set_valign(Align::Fill);
    layer.set_visible(false);
    layer.add_css_class("browser-catcher");
    let click = gtk4::GestureClick::new();
    let panel = panel.clone();
    click.connect_released(move |_, _, _, _| close(&panel));
    layer.add_controller(click);
    layer
}

fn remember_catcher(panel: &gtk4::Box, catcher: &gtk4::Box) {
    unsafe { panel.set_data(CATCHER, catcher.clone()) };
}

fn set_open(panel: &gtk4::Box, open: bool) {
    panel.set_visible(open);
    if let Some(catcher) = catcher_of(panel) {
        catcher.set_visible(open);
    }
    if !open {
        hide_card(panel);
    }
}

fn catcher_of(panel: &gtk4::Box) -> Option<gtk4::Box> {
    let ptr = unsafe { panel.data::<gtk4::Box>(CATCHER) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn center_box() -> gtk4::Box {
    let slot = gtk4::Box::new(Orientation::Vertical, 0);
    slot.set_halign(Align::Center);
    slot.set_valign(Align::Center);
    slot.set_hexpand(false);
    slot.set_vexpand(false);
    slot.set_overflow(gtk4::Overflow::Visible);
    slot.set_visible(false);
    slot.append(&face());
    slot
}

/// Fundo pintado. O slot de fora pode variar; esta caixa acompanha só o conteúdo.
fn face() -> gtk4::Box {
    let face = gtk4::Box::new(Orientation::Vertical, 0);
    face.add_css_class("center-card");
    face.set_halign(Align::Center);
    face.set_valign(Align::Center);
    face.set_hexpand(false);
    face.set_vexpand(false);
    face.add_tick_callback(|face, _| {
        hug(face);
        ControlFlow::Continue
    });
    face
}

fn hug(face: &gtk4::Box) {
    let Some(body) = face.first_child() else { return };
    let (width, height) = outer_size(&body);
    if width <= 0 || height <= 0 || face_size(face) == (width, height) {
        return;
    }
    face.set_size_request(width, height);
    if let Some(slot) = face.parent() {
        slot.queue_resize();
    }
}

fn face_size(face: &gtk4::Box) -> (i32, i32) {
    (face.width_request(), face.height_request())
}

fn outer_size(body: &gtk4::Widget) -> (i32, i32) {
    let (width, height) = kids_size(body);
    (
        width + body.margin_start() + body.margin_end(),
        height + body.margin_top() + body.margin_bottom(),
    )
}

fn kids_size(body: &gtk4::Widget) -> (i32, i32) {
    let gap = body.downcast_ref::<gtk4::Box>().map(|box_| box_.spacing()).unwrap_or(0);
    let mut width = 0;
    let mut height = 0;
    let mut count = 0;
    let mut child = body.first_child();
    while let Some(widget) = child {
        if widget.is_visible() {
            width = width.max(natural(&widget, true));
            height += natural(&widget, false);
            count += 1;
        }
        child = widget.next_sibling();
    }
    if count > 1 {
        height += gap * (count - 1);
    }
    (width, height)
}

fn natural(widget: &gtk4::Widget, across: bool) -> i32 {
    let axis = if across { Orientation::Horizontal } else { Orientation::Vertical };
    let (_, size, _, _) = widget.measure(axis, -1);
    size
}

fn remember_card(panel: &gtk4::Box, card: &gtk4::Box) {
    unsafe { panel.set_data(CARD, card.clone()) };
}

fn card_of(panel: &gtk4::Box) -> Option<gtk4::Box> {
    let ptr = unsafe { panel.data::<gtk4::Box>(CARD) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn show_card(panel: &gtk4::Box, body: &impl IsA<gtk4::Widget>) {
    let Some(slot) = card_of(panel) else { return };
    let Some(face) = face_of(&slot) else { return };
    inset(body);
    set_body(&face, body);
    slot.set_size_request(-1, -1);
    slot.set_visible(true);
    show_catcher(panel);
}

fn face_of(slot: &gtk4::Box) -> Option<gtk4::Box> {
    slot.first_child()?.downcast().ok()
}

/// Margem no conteúdo. A caixa do overlay não usa padding, senão corta o último botão.
fn inset(body: &impl IsA<gtk4::Widget>) {
    let body = body.as_ref();
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.set_margin_start(16);
    body.set_margin_end(16);
}

fn hide_card(panel: &gtk4::Box) {
    if let Some(card) = card_of(panel) {
        card.set_visible(false);
    }
    if !panel.is_visible() {
        hide_catcher(panel);
    }
}

fn show_catcher(panel: &gtk4::Box) {
    if let Some(catcher) = catcher_of(panel) {
        catcher.set_visible(true);
    }
}

fn hide_catcher(panel: &gtk4::Box) {
    if let Some(catcher) = catcher_of(panel) {
        catcher.set_visible(false);
    }
}

fn error_label() -> Label {
    let label = Label::new(None);
    label.add_css_class("form-error");
    label.set_wrap(true);
    label.set_justify(gtk4::Justification::Center);
    label.set_halign(Align::Center);
    label.set_visible(false);
    label
}

fn set_error(label: &Label, text: &str) {
    label.set_text(text);
    label.set_visible(true);
    show_error(label);
}

fn show_error(label: &Label) {
    if label.parent().is_some() {
        return;
    }
    let Some(host) = error_host(label) else { return };
    let after = host.first_child().and_then(|widget| widget.next_sibling());
    host.insert_child_after(label, after.as_ref());
}

fn error_host(label: &Label) -> Option<gtk4::Box> {
    let ptr = unsafe { label.data::<gtk4::Box>("error-host") }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

fn focus_later(entry: gtk4::Entry) {
    gtk4::glib::idle_add_local_once(move || {
        entry.grab_focus();
    });
}

fn toggle(panel: &gtk4::Box, ui: &Ui) {
    if ui.state.borrow().root.is_none() {
        close(panel);
        return;
    }
    if panel.is_visible() {
        close(panel);
        return;
    }
    land_on_file(ui);
    show(panel, ui);
    set_open(panel, true);
}

/// Grade abre na pasta do arquivo que está aberto.
fn land_on_file(ui: &Ui) {
    let mut state = ui.state.borrow_mut();
    let Some(parent) = open_parent(&state) else { return };
    state.folder = Some(parent);
    state.showing_favorites = false;
}

fn open_parent(state: &State) -> Option<PathBuf> {
    let file = state.file.as_ref()?;
    let root = state.root.as_ref()?;
    let parent = file.parent()?;
    parent.starts_with(root).then(|| parent.to_path_buf())
}

fn show(panel: &gtk4::Box, ui: &Ui) {
    set_body(panel, &browser(ui, panel));
}

fn set_body(panel: &gtk4::Box, body: &impl IsA<gtk4::Widget>) {
    while let Some(child) = panel.first_child() {
        panel.remove(&child);
    }
    panel.append(body);
}

fn browser(ui: &Ui, popover: &gtk4::Box) -> gtk4::Box {
    let column = gtk4::Box::new(Orientation::Vertical, 8);
    column.set_hexpand(true);
    column.set_vexpand(false);
    column.set_valign(Align::Start);
    column.append(&header(ui, popover));
    column.append(&file_list(ui, popover));
    column
}

fn header(ui: &Ui, popover: &gtk4::Box) -> gtk4::Box {
    let row = gtk4::Box::new(Orientation::Horizontal, 4);
    row.append(&back_button(ui, popover));
    append_switch(&row, ui);
    row.append(&spacer());
    append_create(&row, ui, popover);
    row
}

fn append_switch(row: &gtk4::Box, ui: &Ui) {
    if at_root(&ui.state.borrow()) {
        row.append(&switch_button(ui));
        row.append(&close_project_button(ui));
    }
}

fn append_create(row: &gtk4::Box, ui: &Ui, popover: &gtk4::Box) {
    if ui.state.borrow().showing_favorites {
        return;
    }
    row.append(&tiny(ui, popover, "Arquivo", false));
    row.append(&tiny(ui, popover, "Pasta", true));
}

fn at_root(state: &State) -> bool {
    !state.showing_favorites && state.folder.is_some() && state.folder == state.root
}

fn spacer() -> gtk4::Box {
    let gap = gtk4::Box::new(Orientation::Horizontal, 0);
    gap.set_hexpand(true);
    gap
}

fn back_button(ui: &Ui, popover: &gtk4::Box) -> Button {
    let button = tiny_button("←", "Pasta anterior");
    let state = ui.state.borrow();
    let in_folder = state.showing_favorites || state.folder != state.root;
    button.set_visible(in_folder);
    drop(state);
    let ui = ui.clone();
    let popover = popover.clone();
    button.connect_clicked(move |_| go_up(&ui, &popover));
    button
}

fn switch_button(ui: &Ui) -> Button {
    let button = tiny_button("Trocar", "Criar ou trocar de projeto");
    let ui = ui.clone();
    button.connect_clicked(move |_| actions::show_switch(&ui));
    button
}

fn close_project_button(ui: &Ui) -> Button {
    let button = tiny_button("Fechar projeto", "Fechar o projeto atual");
    let ui = ui.clone();
    button.connect_clicked(move |_| actions::close_project(&ui));
    button
}

fn tiny(ui: &Ui, popover: &gtk4::Box, label: &str, folder: bool) -> Button {
    let tip = if folder { "Nova pasta aqui" } else { "Novo arquivo vazio aqui" };
    let button = tiny_button(label, tip);
    let ui = ui.clone();
    let popover = popover.clone();
    button.connect_clicked(move |_| ask_create(&ui, &popover, folder));
    button
}

fn tiny_button(label: &str, tip: &str) -> Button {
    let button = Button::builder().label(label).tooltip_text(tip).build();
    button.add_css_class("tiny");
    button
}

fn go_up(ui: &Ui, popover: &gtk4::Box) {
    let mut state = ui.state.borrow_mut();
    if state.showing_favorites {
        state.showing_favorites = false;
        drop(state);
        refresh(popover, ui);
        return;
    }
    let Some(folder) = state.folder.clone() else { return };
    let Some(root) = state.root.clone() else { return };
    let Some(parent) = folder.parent() else { return };
    if folder != root && parent.starts_with(&root) {
        state.folder = Some(parent.to_path_buf());
    }
    drop(state);
    refresh(popover, ui);
}

fn ask_create(ui: &Ui, panel: &gtk4::Box, folder: bool) {
    let ui = ui.clone();
    let panel = panel.clone();
    gtk4::glib::idle_add_local_once(move || open_create(&ui, &panel, folder));
}

fn open_create(ui: &Ui, panel: &gtk4::Box, folder: bool) {
    let entry = gtk4::Entry::new();
    let error = error_label();
    show_card(panel, &name_form(ui, panel, &entry, &error, folder));
    focus_later(entry);
}

fn name_form(ui: &Ui, panel: &gtk4::Box, entry: &gtk4::Entry, error: &Label, folder: bool) -> gtk4::Box {
    let form = gtk4::Box::new(Orientation::Vertical, 8);
    form.set_halign(Align::Center);
    form.set_valign(Align::Start);
    form.set_vexpand(false);
    form.append(&Label::new(Some(form_title(folder))));
    entry.set_width_request(240);
    form.append(entry);
    form.append(&name_actions(ui, panel, entry, error, folder));
    remember_error(&form, error);
    form
}

fn remember_error(form: &gtk4::Box, error: &Label) {
    unsafe { error.set_data("error-host", form.clone()) };
}

fn form_title(folder: bool) -> &'static str {
    if folder { "Nome da pasta" } else { "Nome do arquivo" }
}

fn name_actions(
    ui: &Ui,
    panel: &gtk4::Box,
    entry: &gtk4::Entry,
    error: &Label,
    folder: bool,
) -> gtk4::Box {
    let row = gtk4::Box::new(Orientation::Horizontal, 8);
    row.set_halign(Align::Center);
    row.append(&form_back(panel));
    row.append(&form_create(ui, panel, entry, error, folder));
    bind_enter(entry, ui, panel, error, folder);
    row
}

fn form_back(panel: &gtk4::Box) -> Button {
    let button = tiny_button("Voltar", "Fecha a caixa");
    let panel = panel.clone();
    button.connect_clicked(move |_| hide_card(&panel));
    button
}

fn form_create(ui: &Ui, panel: &gtk4::Box, entry: &gtk4::Entry, error: &Label, folder: bool) -> Button {
    let button = tiny_button("Criar", "Cria aqui");
    let ui = ui.clone();
    let panel = panel.clone();
    let entry = entry.clone();
    let error = error.clone();
    button.connect_clicked(move |_| submit_name(&entry, &error, &ui, &panel, folder));
    button
}

fn bind_enter(entry: &gtk4::Entry, ui: &Ui, panel: &gtk4::Box, error: &Label, folder: bool) {
    let ui = ui.clone();
    let panel = panel.clone();
    let error = error.clone();
    entry.connect_activate(move |entry| submit_name(entry, &error, &ui, &panel, folder));
}

fn submit_name(entry: &gtk4::Entry, error: &Label, ui: &Ui, panel: &gtk4::Box, folder: bool) {
    let name = entry.text().trim().to_string();
    if name.is_empty() {
        return;
    }
    match new_path(ui, &name) {
        Ok(path) => write_new(ui, panel, &path, folder, error),
        Err(msg) => set_error(error, msg),
    }
}

fn new_path(ui: &Ui, name: &str) -> Result<PathBuf, &'static str> {
    if !project::valid_name(name) {
        return Err("Nome inválido");
    }
    let dir = ui.state.borrow().folder.clone().ok_or("Nome inválido")?;
    let path = dir.join(name.trim());
    if path.exists() {
        return Err("Já existe");
    }
    Ok(path)
}

fn write_new(ui: &Ui, panel: &gtk4::Box, path: &std::path::Path, folder: bool, error: &Label) {
    if let Err(err) = create_path(path, folder) {
        set_error(error, &err.to_string());
        return;
    }
    finish_create(ui, panel, path, folder);
}

fn create_path(path: &std::path::Path, folder: bool) -> std::io::Result<()> {
    if folder { fs::create_dir(path) } else { fs::write(path, "") }
}

fn finish_create(ui: &Ui, popover: &gtk4::Box, path: &std::path::Path, folder: bool) {
    hide_card(popover);
    if folder {
        refresh(popover, ui);
        return;
    }
    actions::open_file(ui, path);
    close(popover);
}

fn file_list(ui: &Ui, popover: &gtk4::Box) -> ScrolledWindow {
    let flow = FlowBox::new();
    flow.set_selection_mode(gtk4::SelectionMode::None);
    flow.set_min_children_per_line(4);
    flow.set_max_children_per_line(4);
    flow.set_column_spacing(GAP as u32);
    flow.set_row_spacing(GAP as u32);
    flow.set_homogeneous(true);
    flow.add_css_class("file-grid");
    flow.set_halign(Align::Start);
    flow.set_valign(Align::Start);
    flow.set_hexpand(false);
    flow.set_vexpand(false);
    fill_flow(&flow, ui, popover);
    lock_grid(&flow);
    let extra = bar_extra(&flow);
    scroll(flow, extra)
}

fn lock_grid(flow: &FlowBox) {
    flow.set_size_request(grid_width(), grid_height());
}

fn bar_extra(flow: &FlowBox) -> i32 {
    let (_, natural, _, _) = flow.measure(gtk4::Orientation::Vertical, grid_width());
    if natural > grid_height() { SCROLL_W } else { 0 }
}

fn fill_flow(flow: &FlowBox, ui: &Ui, popover: &gtk4::Box) {
    for item in items(&ui.state.borrow()) {
        flow.insert(&cell(&item, ui, popover), -1);
    }
}

fn scroll(flow: FlowBox, extra: i32) -> ScrolledWindow {
    let width = grid_width() + extra;
    let scroll = ScrolledWindow::builder().child(&flow).build();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_overlay_scrolling(false);
    scroll.set_propagate_natural_width(false);
    scroll.set_propagate_natural_height(false);
    scroll.set_min_content_width(width);
    scroll.set_max_content_width(width);
    scroll.set_min_content_height(grid_height());
    scroll.set_max_content_height(grid_height());
    scroll.set_size_request(width, grid_height());
    scroll
}

fn grid_width() -> i32 {
    4 * TILE_W + 3 * GAP
}

fn grid_height() -> i32 {
    4 * TILE_H + 3 * GAP
}

fn cell(item: &Item, ui: &Ui, popover: &gtk4::Box) -> Overlay {
    let overlay = Overlay::new();
    overlay.set_valign(Align::Start);
    overlay.set_vexpand(false);
    overlay.set_child(Some(&tile_button(item, ui, popover)));
    if !item.folder {
        overlay.add_overlay(&corner_star(item, ui, popover));
    }
    overlay
}

fn tile_button(item: &Item, ui: &Ui, popover: &gtk4::Box) -> Button {
    let button = Button::builder()
        .tooltip_text(&item.path.display().to_string())
        .child(&tile_face(item))
        .build();
    button.add_css_class("file-tile");
    button.set_valign(Align::Start);
    button.set_vexpand(false);
    let path = item.path.clone();
    let folder = item.folder;
    let favorites_dir = item.favorites_dir;
    let ui = ui.clone();
    let popover = popover.clone();
    button.connect_clicked(move |_| activate(&ui, &popover, &path, folder, favorites_dir));
    button
}

fn tile_face(item: &Item) -> gtk4::Box {
    let face = gtk4::Box::new(Orientation::Vertical, 4);
    face.set_halign(Align::Center);
    face.append(&icon_label(glyph(item)));
    face.append(&name_label(&item.name));
    face
}

fn icon_label(glyph: &str) -> Label {
    Label::builder().label(glyph).css_classes(["file-icon"]).halign(Align::Center).build()
}

fn glyph(item: &Item) -> &'static str {
    if item.favorites_dir {
        "⭐"
    } else if item.folder {
        "📁"
    } else {
        file_glyph(&item.name)
    }
}

fn file_glyph(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|pair| pair.1) {
        Some("rs") => "🦀",
        Some("cpp") | Some("h") | Some("hpp") => "📘",
        Some("png") | Some("jpg") | Some("jpeg") | Some("webp") => "🖼️",
        Some("sh") => "⚙️",
        Some("md") | Some("txt") => "📝",
        _ => "📄",
    }
}

fn name_label(name: &str) -> Label {
    let label = Label::builder()
        .label(name)
        .ellipsize(gtk4::pango::EllipsizeMode::End)
        .max_width_chars(12)
        .halign(Align::Center)
        .css_classes(["file-name"])
        .build();
    label.set_xalign(0.5);
    label
}

fn corner_star(item: &Item, ui: &Ui, popover: &gtk4::Box) -> Button {
    let button = star_button(item, ui, popover);
    button.set_halign(Align::End);
    button.set_valign(Align::Start);
    button
}

fn star_button(item: &Item, ui: &Ui, popover: &gtk4::Box) -> Button {
    let mark = if item.favorite { "★" } else { "☆" };
    let button = Button::with_label(mark);
    button.add_css_class("star");
    button.set_tooltip_text(Some("Favorito"));
    let path = item.path.clone();
    let ui = ui.clone();
    let popover = popover.clone();
    button.connect_clicked(move |_| toggle_star(&ui, &popover, &path));
    button
}

fn activate(ui: &Ui, popover: &gtk4::Box, path: &std::path::Path, folder: bool, favorites_dir: bool) {
    if favorites_dir {
        ui.state.borrow_mut().showing_favorites = true;
        refresh(popover, ui);
        return;
    }
    if folder {
        let mut state = ui.state.borrow_mut();
        state.showing_favorites = false;
        state.folder = Some(path.to_path_buf());
        drop(state);
        refresh(popover, ui);
        return;
    }
    if actions::open_file(ui, path) {
        close(popover);
    }
}

fn toggle_star(ui: &Ui, popover: &gtk4::Box, path: &std::path::Path) {
    let mut state = ui.state.borrow_mut();
    if let Some(index) = state.favorites.iter().position(|item| item == path) {
        state.favorites.remove(index);
    } else {
        state.favorites.push(path.to_path_buf());
    }
    if let Some(root) = state.root.clone() {
        let _ = project::save_favorites(&root, &state.favorites);
    }
    drop(state);
    refresh(popover, ui);
}

fn refresh(popover: &gtk4::Box, ui: &Ui) {
    let popover = popover.clone();
    let ui = ui.clone();
    gtk4::glib::idle_add_local_once(move || show(&popover, &ui));
}

fn items(state: &State) -> Vec<Item> {
    if state.showing_favorites {
        return favorite_items(state);
    }
    let mut listed = real_items(state);
    if state.folder.is_some() && state.folder == state.root {
        listed.insert(0, favorites_dir());
    }
    listed
}

fn favorites_dir() -> Item {
    Item {
        path: PathBuf::new(),
        name: "Favoritos".into(),
        folder: true,
        favorite: true,
        favorites_dir: true,
    }
}

fn real_items(state: &State) -> Vec<Item> {
    let Some(folder) = &state.folder else { return Vec::new() };
    let mut found = folder_items(folder, &HashSet::new());
    mark_stars(&mut found, &state.favorites);
    found
}

fn mark_stars(items: &mut [Item], favs: &[PathBuf]) {
    for item in items {
        item.favorite = favs.iter().any(|path| path == &item.path);
    }
}

fn favorite_items(state: &State) -> Vec<Item> {
    state.favorites.iter().filter_map(|path| favorite_item(path)).collect()
}

fn favorite_item(path: &std::path::Path) -> Option<Item> {
    if !path.is_file() {
        return None;
    }
    Some(Item {
        name: path.file_name()?.to_str()?.to_string(),
        path: path.to_path_buf(),
        folder: false,
        favorite: true,
        favorites_dir: false,
    })
}

fn folder_items(folder: &std::path::Path, seen: &HashSet<PathBuf>) -> Vec<Item> {
    let mut found = read_entries(folder, seen);
    found.sort_by(|a, b| b.folder.cmp(&a.folder).then(a.name.cmp(&b.name)));
    found
}

fn read_entries(folder: &std::path::Path, seen: &HashSet<PathBuf>) -> Vec<Item> {
    let Ok(read) = fs::read_dir(folder) else { return Vec::new() };
    read.filter_map(|entry| entry.ok()).filter_map(|entry| entry_item(entry, seen)).collect()
}

fn entry_item(entry: fs::DirEntry, seen: &HashSet<PathBuf>) -> Option<Item> {
    let name = entry.file_name().to_str()?.to_string();
    if name.starts_with('.') {
        return None;
    }
    let path = entry.path();
    if seen.contains(&path) {
        return None;
    }
    let folder = entry.file_type().ok()?.is_dir();
    Some(Item { folder, path, name, favorite: false, favorites_dir: false })
}
