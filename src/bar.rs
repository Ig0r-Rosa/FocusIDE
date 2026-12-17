//! Barra fina do topo.

use std::cell::Cell;
use std::rc::Rc;

use gtk4::glib::{ControlFlow, object::ObjectExt};
use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Image, Label, MenuButton, Orientation, Overlay};

use crate::icons;

const FULL_TITLE: &str = "full-title";
const TITLE_LIMIT: f64 = 0.30;

pub struct Bar {
    pub widget: Overlay,
    pub recent: Button,
    pub project: Button,
    pub organize: Button,
    pub markdown: Button,
    pub config: Button,
    pub scripts: MenuButton,
    pub checkpoint: Button,
    pub terminal: Button,
    pub compile: Button,
    pub run: Button,
    pub title: Label,
}

pub fn build() -> Bar {
    let recent = icon_button(icons::recent(), "Recentes");
    let project = icon_button(icons::files(), "Projeto");
    let organize = icon_button(icons::organize(), "Organizar código");
    let markdown = Button::with_label("MD: Preview");
    markdown.add_css_class("bar");
    markdown.set_tooltip_text(Some("Alternar entre preview Markdown e editor"));
    // Switching from WebKit to the source view should not require a first
    // click just to move keyboard focus onto this toolbar control.
    markdown.set_focus_on_click(false);
    markdown.set_visible(false);
    let config = icon_button(icons::settings(), "Config");
    let scripts = scripts_menu();
    let checkpoint = checkpoint_button();
    let terminal = icon_button(icons::terminal(), "Terminal");
    let compile = icon_button(icons::compile(), "Compilar");
    let run = icon_button(icons::run(), "Executar");
    let title = project_name();
    let row = button_row(&recent, &project, &organize, &markdown, &config, &scripts, &checkpoint, &terminal, &compile, &run);
    let overlay = Overlay::builder().child(&row).build();
    overlay.add_overlay(&title);
    set_title(&title, "FocusIDE");
    watch_width(&overlay, &title);
    Bar { widget: overlay, recent, project, organize, markdown, config, scripts, checkpoint, terminal, compile, run, title }
}

/// Grava o nome inteiro e mostra a versão que cabe no centro da janela.
pub fn set_title(label: &Label, full: &str) {
    unsafe { label.set_data(FULL_TITLE, full.to_string()) };
    apply_title(label);
}

fn button_row(
    recent: &Button,
    project: &Button,
    organize: &Button,
    markdown: &Button,
    config: &Button,
    scripts: &MenuButton,
    checkpoint: &Button,
    terminal: &Button,
    compile: &Button,
    run: &Button,
) -> Box {
    let bar = Box::builder()
        .orientation(Orientation::Horizontal)
        .css_classes(["topbar"])
        .build();
    bar.append(&side(&left_buttons(recent, project, organize, config, markdown)));
    bar.append(&gap());
    bar.append(&side(&right_buttons(scripts, checkpoint, terminal, compile, run)));
    bar
}

fn gap() -> Box {
    let gap = Box::new(Orientation::Horizontal, 0);
    gap.set_hexpand(true);
    gap
}

fn side(buttons: &[gtk4::Widget]) -> Box {
    let row = Box::new(Orientation::Horizontal, 4);
    for button in buttons {
        row.append(button);
    }
    row
}

fn left_buttons(recent: &Button, project: &Button, organize: &Button, config: &Button, markdown: &Button) -> Vec<gtk4::Widget> {
    vec![
        recent.clone().into(),
        project.clone().into(),
        organize.clone().into(),
        config.clone().into(),
        markdown.clone().into(),
    ]
}

fn right_buttons(
    scripts: &MenuButton,
    checkpoint: &Button,
    terminal: &Button,
    compile: &Button,
    run: &Button,
) -> Vec<gtk4::Widget> {
    vec![
        scripts.clone().into(),
        checkpoint.clone().into(),
        terminal.clone().into(),
        compile.clone().into(),
        run.clone().into(),
    ]
}

fn project_name() -> Label {
    let name = Label::builder()
        .halign(Align::Center)
        .valign(Align::Center)
        .css_classes(["project-name"])
        .build();
    name.set_xalign(0.5);
    name.set_can_target(false);
    name
}

fn watch_width(bar: &Overlay, title: &Label) {
    let title = title.clone();
    let seen = Rc::new(Cell::new(0));
    bar.add_tick_callback(move |bar, _| {
        resize_title(bar, &title, &seen);
        ControlFlow::Continue
    });
}

fn resize_title(bar: &Overlay, title: &Label, seen: &Cell<i32>) {
    let width = bar.width();
    if width > 0 && width != seen.get() {
        seen.set(width);
        apply_title(title);
    }
}

fn apply_title(label: &Label) {
    let Some(full) = stored_title(label) else { return };
    let width = label.parent().map(|bar| bar.width()).unwrap_or(0);
    let shown = fitted(label, &full, width);
    if label.label().as_str() != shown {
        label.set_label(&shown);
    }
    let tip = (shown != full).then_some(full.as_str());
    label.set_tooltip_text(tip);
}

fn stored_title(label: &Label) -> Option<String> {
    let ptr = unsafe { label.data::<String>(FULL_TITLE) }?;
    Some(unsafe { ptr.as_ref() }.clone())
}

/// Até 30% da janela. Acima disso, corta e põe "..." no fim.
pub fn fit_text(label: &Label, full: &str, window: i32) -> String {
    fitted(label, full, window)
}

fn fitted(label: &Label, full: &str, bar_width: i32) -> String {
    if bar_width <= 0 {
        return full.to_string();
    }
    let max = (bar_width as f64 * TITLE_LIMIT) as i32;
    let layout = label.create_pango_layout(Some(full));
    if layout.pixel_size().0 <= max {
        return full.to_string();
    }
    cut_to(full, &layout, max)
}

fn cut_to(full: &str, layout: &gtk4::pango::Layout, max: i32) -> String {
    let mut count = full.chars().count();
    while count > 0 {
        count -= 1;
        let text = format!("{}...", full.chars().take(count).collect::<String>());
        layout.set_text(&text);
        if layout.pixel_size().0 <= max {
            return text;
        }
    }
    "...".into()
}

fn checkpoint_button() -> Button {
    let button = icon_button(icons::checkpoint(), "Criar ou atualizar checkpoint do arquivo");
    button.set_margin_start(8);
    button
}

fn icon_button(image: Image, tip: &str) -> Button {
    let button = Button::builder()
        .tooltip_text(tip)
        .css_classes(["bar", "icon"])
        .child(&image)
        .build();
    button
}

fn scripts_menu() -> MenuButton {
    let menu = MenuButton::builder()
        .label("Scripts")
        .tooltip_text("Outros scripts da pasta scripts/")
        .css_classes(["bar"])
        .build();
    menu.set_popover(Some(&gtk4::Popover::new()));
    menu
}
