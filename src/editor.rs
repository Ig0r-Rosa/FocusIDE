//! Editor de texto, margem lateral e espaço no topo.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use gtk4::glib::ControlFlow;
use gtk4::prelude::*;
use gtk4::{Align, Box, CssProvider, Label, Orientation, ScrolledWindow};
use sourceview5::prelude::*;
use sourceview5::{Buffer, LanguageManager, View};

use crate::config::{self, Look};

#[derive(Clone)]
pub struct Editor {
    pub widget: Box,
    pub view: View,
    buffer: Buffer,
    edges: Rc<Edges>,
}

struct Edges {
    left: Box,
    right: Box,
    look: RefCell<Look>,
}

pub fn build() -> Editor {
    let column = Box::new(Orientation::Vertical, 0);
    column.set_vexpand(true);
    let (row, buffer, view, edges) = source_area(config::load());
    column.append(&row);
    column.append(&cursor_bar(&buffer));
    Editor { widget: column, view, buffer, edges }
}

impl Editor {
    pub fn load(&self, path: &Path) -> std::io::Result<()> {
        let text = std::fs::read_to_string(path)?;
        self.load_text(path, &text);
        self.view.grab_focus();
        Ok(())
    }

    pub fn reload(&self, path: &Path) -> std::io::Result<()> {
        let text = std::fs::read_to_string(path)?;
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        let current = self.buffer.text(&start, &end, true);
        if current.as_str() == text {
            return Ok(());
        }
        let cursor = self.buffer.cursor_position();
        self.load_text(path, &text);
        let mut iter = self.buffer.iter_at_offset(cursor.min(self.buffer.char_count()));
        self.buffer.place_cursor(&iter);
        // scroll to cursor
        self.view.scroll_to_iter(&mut iter, 0.1, false, 0.0, 0.0);
        Ok(())
    }

    fn load_text(&self, path: &Path, text: &str) {
        self.buffer.set_text(text);
        let lang = LanguageManager::default().guess_language(Some(path), None);
        self.buffer.set_language(lang.as_ref());
        self.buffer.set_modified(false);
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        let text = self.buffer.text(&start, &end, true);
        std::fs::write(path, text.as_str())?;
        self.buffer.set_modified(false);
        Ok(())
    }

    pub fn is_modified(&self) -> bool {
        self.buffer.is_modified()
    }

    pub fn look(&self) -> Look {
        *self.edges.look.borrow()
    }

    pub fn set_look(&self, look: Look) {
        *self.edges.look.borrow_mut() = look;
    }
}

fn source_area(look: Look) -> (Box, Buffer, View, Rc<Edges>) {
    let buffer = Buffer::new(None);
    buffer.set_highlight_syntax(true);
    let color = apply_dark_scheme(&buffer);
    paint_edges(&color);
    let view = View::with_buffer(&buffer);
    tune_view(&view);
    let edges = edges(look);
    let row = edge_row(&edges, &view);
    watch_edges(&row, &edges, &view);
    (row, buffer, view, edges)
}

fn edges(look: Look) -> Rc<Edges> {
    Rc::new(Edges {
        left: edge("edge-left"),
        right: edge("edge-right"),
        look: RefCell::new(look),
    })
}

fn edge(class: &str) -> Box {
    let side = Box::new(Orientation::Vertical, 0);
    side.add_css_class(class);
    side.set_vexpand(true);
    side
}

fn edge_row(edges: &Edges, view: &View) -> Box {
    let row = Box::new(Orientation::Horizontal, 0);
    row.set_vexpand(true);
    row.append(&edges.left);
    row.append(&scroll(view));
    row.append(&edges.right);
    row
}

fn scroll(view: &View) -> ScrolledWindow {
    ScrolledWindow::builder().hexpand(true).vexpand(true).child(view).build()
}

fn watch_edges(row: &Box, edges: &Rc<Edges>, view: &View) {
    let edges = edges.clone();
    let view = view.clone();
    let seen = Rc::new(Cell::new((0, 0, 0, 0)));
    row.add_tick_callback(move |row, _| {
        fit_edges(row, &edges, &view, &seen);
        ControlFlow::Continue
    });
}

fn fit_edges(row: &Box, edges: &Edges, view: &View, seen: &Cell<(i32, i32, i32, i32)>) {
    let look = *edges.look.borrow();
    let key = (row.width(), look.left, look.right, look.top_lines);
    if row.width() <= 0 || key == seen.get() {
        return;
    }
    seen.set(key);
    edges.left.set_width_request(percent(row.width(), look.left));
    edges.right.set_width_request(percent(row.width(), look.right));
    view.set_top_margin(line_px(view) * look.top_lines.max(0));
}

fn percent(width: i32, value: i32) -> i32 {
    (width as f64 * value.clamp(0, 40) as f64 / 100.0) as i32
}

fn line_px(view: &View) -> i32 {
    view.create_pango_layout(Some("Ag")).pixel_size().1.max(1)
}

fn tune_view(view: &View) {
    view.set_monospace(true);
    view.set_show_line_numbers(true);
    view.set_tab_width(4);
    view.set_insert_spaces_instead_of_tabs(true);
    view.set_auto_indent(true);
    view.set_highlight_current_line(true);
}

fn apply_dark_scheme(buffer: &Buffer) -> String {
    let manager = sourceview5::StyleSchemeManager::default();
    for name in ["Adwaita-dark", "classic-dark", "oblivion"] {
        if let Some(scheme) = manager.scheme(name) {
            buffer.set_style_scheme(Some(&scheme));
            return scheme_color(&scheme);
        }
    }
    "#1d1d20".into()
}

fn scheme_color(scheme: &sourceview5::StyleScheme) -> String {
    scheme
        .style("text")
        .and_then(|style| style.background())
        .map(|color| color.to_string())
        .filter(|color| safe_color(color))
        .unwrap_or_else(|| "#1d1d20".into())
}

fn safe_color(color: &str) -> bool {
    let ok = |c: char| c.is_ascii_hexdigit() || matches!(c, '#' | '(' | ')' | ',' | ' ' | '.' | '%');
    !color.is_empty() && color.len() <= 32 && color.chars().all(ok)
}

/// Degradê da barra até a cor real do texto. A borda escura some.
fn paint_edges(color: &str) {
    let css = format!(
        ".edge-left {{ background-image: linear-gradient(to right, #11111b, {color}); }}\
         .edge-right {{ background-image: linear-gradient(to left, #11111b, {color}); }}\
         textview border {{ background-color: {color}; }}"
    );
    let provider = CssProvider::new();
    provider.load_from_string(&css);
    let Some(display) = gtk4::gdk::Display::default() else { return };
    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_USER,
    );
}

fn cursor_bar(buffer: &Buffer) -> Label {
    let label = Label::builder()
        .label("Ln 1, Col 1")
        .halign(Align::Start)
        .css_classes(["footer"])
        .build();
    watch_cursor(buffer, &label);
    label
}

fn watch_cursor(buffer: &Buffer, label: &Label) {
    let label = label.clone();
    buffer.connect_mark_set(move |buffer, _, mark| {
        if mark.name().as_deref() == Some("insert") {
            show_cursor(buffer, &label);
        }
    });
}

fn show_cursor(buffer: &Buffer, label: &Label) {
    let here = buffer.iter_at_mark(&buffer.get_insert());
    let line = here.line() + 1;
    let column = here.line_offset() + 1;
    label.set_text(&format!("Ln {line}, Col {column}"));
}
