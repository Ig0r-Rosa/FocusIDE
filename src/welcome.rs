//! Tela inicial, sem pasta aberta. Mesmo centro da janela que o título.

use std::cell::Cell;
use std::rc::Rc;

use gtk4::glib::{ControlFlow, object::ObjectExt};
use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Label, Orientation, Overlay, Widget};

use crate::actions;
use crate::bar;
use crate::ui::Ui;

const FULL: &str = "full-label";

pub fn page(ui: &Ui) -> Overlay {
    let column = column();
    column.append(&hint("Crie um projeto ou abra uma pasta"));
    column.append(&actions::choices(ui));
    frame(column)
}

pub fn blank() -> Overlay {
    let column = column();
    column.append(&hint("Abra um arquivo na pasta do projeto"));
    frame(column)
}

fn column() -> Box {
    let column = Box::new(Orientation::Vertical, 14);
    column.set_halign(Align::Center);
    column.set_valign(Align::Center);
    column
}

/// Coluna solta no meio da área, como o título na barra.
fn frame(column: Box) -> Overlay {
    let fill = Box::new(Orientation::Horizontal, 0);
    fill.set_hexpand(true);
    fill.set_vexpand(true);
    let overlay = Overlay::builder().child(&fill).build();
    overlay.add_overlay(&column);
    watch(&overlay, &column);
    overlay
}

fn hint(text: &str) -> Label {
    let label = Label::builder()
        .label(text)
        .halign(Align::Center)
        .justify(gtk4::Justification::Center)
        .css_classes(["hint"])
        .build();
    label.set_xalign(0.5);
    label
}

fn watch(overlay: &Overlay, column: &Box) {
    let column = column.clone();
    let seen = Rc::new(Cell::new((0, 0)));
    overlay.add_tick_callback(move |overlay, _| {
        refit(overlay, &column, &seen);
        ControlFlow::Continue
    });
}

fn refit(overlay: &Overlay, column: &Box, seen: &Cell<(i32, i32)>) {
    let width = window_width(overlay);
    let buttons = button_count(column);
    if width <= 0 || (width, buttons) == seen.get() {
        return;
    }
    seen.set((width, buttons));
    fit_column(column, width);
}

fn button_count(column: &Box) -> i32 {
    let mut count = 0;
    let mut child = column.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if let Some(host) = widget.downcast_ref::<Box>() {
            count += count_buttons(host);
        }
        child = next;
    }
    count
}

fn count_buttons(host: &Box) -> i32 {
    let mut count = 0;
    let mut child = host.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if widget.downcast_ref::<Button>().is_some() {
            count += 1;
        }
        child = next;
    }
    count
}

fn window_width(widget: &impl IsA<Widget>) -> i32 {
    let mut current = widget.clone().upcast();
    while let Some(parent) = current.parent() {
        current = parent;
    }
    current.width()
}

fn fit_column(column: &Box, window: i32) {
    let mut child = column.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if let Some(label) = widget.downcast_ref::<Label>() {
            show_fitted(label, window);
        }
        if let Some(host) = widget.downcast_ref::<Box>() {
            fit_buttons(host, window);
        }
        child = next;
    }
}

fn fit_buttons(host: &Box, window: i32) {
    let width = shared_width(host, window);
    let mut child = host.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if let Some(button) = widget.downcast_ref::<Button>() {
            show_fitted(&button_text(button), window);
            if button.width_request() != width {
                button.set_width_request(width);
            }
        }
        child = next;
    }
}

fn shared_width(host: &Box, window: i32) -> i32 {
    let max = (window as f64 * 0.30) as i32;
    let mut widest = 180;
    let mut child = host.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if let Some(button) = widget.downcast_ref::<Button>() {
            widest = widest.max(text_width(&button_text(button)) + 36);
        }
        child = next;
    }
    widest.min(max).max(1)
}

fn show_fitted(label: &Label, window: i32) {
    let full = full_text(label);
    let shown = bar::fit_text(label, &full, window);
    if label.label().as_str() != shown {
        label.set_label(&shown);
    }
    let tip = (shown != full).then_some(full.as_str());
    label.set_tooltip_text(tip);
}

fn button_text(button: &Button) -> Label {
    button.child().and_downcast::<Label>().expect("texto do botão")
}

fn text_width(label: &Label) -> i32 {
    label.create_pango_layout(Some(&full_text(label))).pixel_size().0
}

fn full_text(label: &Label) -> String {
    if let Some(ptr) = unsafe { label.data::<String>(FULL) } {
        return unsafe { ptr.as_ref() }.clone();
    }
    let text = label.label().to_string();
    unsafe { label.set_data(FULL, text.clone()) };
    text
}
