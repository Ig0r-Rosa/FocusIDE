//! Editor de texto, margem lateral e espaço no topo.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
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
    hier: Rc<RefCell<Hier>>,
    font_css: Rc<CssProvider>,
    current_file: Rc<RefCell<Option<std::path::PathBuf>>>,
    checkpoint: Rc<RefCell<Option<(std::path::PathBuf, Option<String>)>>>,
    checkpoint_changes: Rc<RefCell<HashMap<i32, crate::checkpoint::Change>>>,
    checkpoint_tag: gtk4::TextTag,
}

struct Edges {
    left: Box,
    right: Box,
    look: RefCell<Look>,
}

struct Hier {
    enabled: bool,
    base: i32,
    step: i32,
    min: i32,
    applying: Cell<bool>,
}

pub fn build() -> Editor {
    let column = Box::new(Orientation::Vertical, 0);
    column.set_vexpand(true);
    let look = config::load();
    let (row, buffer, view, edges) = source_area(look.clone());
    let checkpoint_tag = gtk4::TextTag::new(Some("focuside-checkpoint-change"));
    checkpoint_tag.set_background_rgba(Some(&gtk4::gdk::RGBA::new(0.98, 0.90, 0.66, 0.05)));
    checkpoint_tag.set_background_full_height(true);
    buffer.tag_table().add(&checkpoint_tag);
    let font_css = Rc::new(CssProvider::new());
    attach_font_css(&view, &font_css);
    let hier = Rc::new(RefCell::new(Hier {
        enabled: look.hierarchy,
        base: look.base_font,
        step: look.font_step,
        min: look.min_font,
        applying: Cell::new(false),
    }));
    let editor = Editor {
        widget: column.clone(),
        view,
        buffer,
        edges,
        hier,
        font_css,
        current_file: Rc::new(RefCell::new(None)),
        checkpoint: Rc::new(RefCell::new(None)),
        checkpoint_changes: Rc::new(RefCell::new(HashMap::new())),
        checkpoint_tag,
    };
    column.append(&row);
    column.append(&cursor_bar(&editor.buffer));
    apply_look_editor(&editor, &look);
    watch_hierarchy(&editor);
    watch_checkpoint(&editor);
    watch_checkpoint_tooltip(&editor);
    editor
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
        *self.current_file.borrow_mut() = Some(path.to_path_buf());
        self.buffer.set_text(text);
        let lang = LanguageManager::default().guess_language(Some(path), None);
        self.buffer.set_language(lang.as_ref());
        self.buffer.set_modified(false);
        self.refresh_checkpoint_marks();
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

    pub fn format_structure(&self) -> bool {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        let source = self.buffer.text(&start, &end, true).to_string();
        let formatted = crate::formatter::format(&source, 4);
        if formatted == source {
            return false;
        }

        let cursor = self.buffer.cursor_position();
        self.buffer.set_text(&formatted);
        self.buffer.set_modified(true);
        let mut iter = self.buffer.iter_at_offset(cursor.min(self.buffer.char_count()));
        self.buffer.place_cursor(&iter);
        self.view.scroll_to_iter(&mut iter, 0.1, false, 0.0, 0.0);
        true
    }

    pub fn text(&self) -> String {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        self.buffer.text(&start, &end, true).to_string()
    }

    pub fn set_checkpoint(&self, checkpoint: Option<(std::path::PathBuf, Option<String>)>) {
        *self.checkpoint.borrow_mut() = checkpoint;
        self.refresh_checkpoint_marks();
    }

    fn refresh_checkpoint_marks(&self) {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        self.buffer.remove_tag(&self.checkpoint_tag, &start, &end);

        let (Some(file), Some((baseline_file, baseline))) =
            (self.current_file.borrow().clone(), self.checkpoint.borrow().clone())
        else {
            self.checkpoint_changes.borrow_mut().clear();
            return;
        };
        if file != baseline_file {
            self.checkpoint_changes.borrow_mut().clear();
            return;
        }
        let changed = crate::checkpoint::changes(baseline.as_deref().unwrap_or(""), &self.text());
        let mut map = HashMap::new();
        for change in changed {
            let line_number = change.line.min(self.buffer.line_count().saturating_sub(1) as usize);
            let line_start = self.buffer.iter_at_line(line_number as i32).unwrap_or_else(|| self.buffer.start_iter());
            let mut line_end = line_start;
            line_end.forward_to_line_end();
            let mut text_start = line_start;
            while text_start.offset() < line_end.offset()
                && text_start.char().is_whitespace()
            {
                text_start.forward_char();
            }
            if text_start.offset() < line_end.offset() {
                self.buffer.apply_tag(&self.checkpoint_tag, &text_start, &line_end);
            }
            map.entry(line_number as i32)
                .and_modify(|existing: &mut crate::checkpoint::Change| {
                    if !change.removed.is_empty() {
                        if !existing.removed.is_empty() {
                            existing.removed.push('\n');
                        }
                        existing.removed.push_str(&change.removed);
                    }
                    if !change.added.is_empty() {
                        if !existing.added.is_empty() {
                            existing.added.push('\n');
                        }
                        existing.added.push_str(&change.added);
                    }
                })
                .or_insert(change);
        }
        *self.checkpoint_changes.borrow_mut() = map;
    }

    pub fn look(&self) -> Look {
        self.edges.look.borrow().clone()
    }

    pub fn set_look(&self, look: Look) {
        *self.edges.look.borrow_mut() = look;
    }
}

fn source_area(look: Look) -> (Box, Buffer, View, Rc<Edges>) {
    let buffer = Buffer::new(None);
    buffer.set_highlight_syntax(true);
    let editor_color = apply_dark_scheme(&buffer);
    paint_edges(&look.base_color, &editor_color);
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
    let seen = Rc::new(Cell::new((0, 0, 0, 0, 0)));
    row.add_tick_callback(move |row, _| {
        fit_edges(row, &edges, &view, &seen);
        ControlFlow::Continue
    });
}

fn fit_edges(row: &Box, edges: &Edges, view: &View, seen: &Cell<(i32, i32, i32, i32, i32)>) {
    let look = edges.look.borrow().clone();
    let key = (row.width(), look.left, look.right, look.top_lines, look.bottom_lines);
    if row.width() <= 0 || key == seen.get() {
        return;
    }
    seen.set(key);
    edges.left.set_width_request(percent(row.width(), look.left));
    edges.right.set_width_request(percent(row.width(), look.right));
    let px = line_px(view);
    view.set_top_margin(px * look.top_lines.max(0));
    view.set_bottom_margin(px * look.bottom_lines.max(0));
}

fn percent(width: i32, value: i32) -> i32 {
    (width as f64 * value.clamp(0, 40) as f64 / 100.0) as i32
}

fn line_px(view: &View) -> i32 {
    view.create_pango_layout(Some("Ag")).pixel_size().1.max(1)
}

fn tune_view(view: &View) {
    // Family is chosen in the editor settings; forcing GtkSourceView's
    // monospace flag overrides the selected font-family CSS.
    view.set_monospace(false);
    view.set_show_line_numbers(true);
    view.set_tab_width(4);
    view.set_insert_spaces_instead_of_tabs(true);
    view.set_auto_indent(true);
    view.set_highlight_current_line(true);
}

/// Esquema escuro de sempre; o fundo do texto vem dele.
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

/// Degradê das margens: começa na cor da IDE e termina no fundo do texto.
fn paint_edges(base: &str, editor: &str) {
    let css = format!(
        "window {{ background-color: {base}; }}\
         .topbar {{ background-color: {base}; }}\
         .footer {{ background-color: {base}; }}\
         textview {{ background-color: {editor}; }}\
         .edge-left {{ background-color: {editor}; background-image: linear-gradient(to right, {base}, {editor}); }}\
         .edge-right {{ background-color: {editor}; background-image: linear-gradient(to left, {base}, {editor}); }}\
         textview border {{ background-color: {editor}; }}"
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

#[allow(deprecated)]
fn attach_font_css(view: &View, provider: &CssProvider) {
    use gtk4::prelude::StyleContextExt;
    let ctx = view.style_context();
    ctx.add_provider(provider, gtk4::STYLE_PROVIDER_PRIORITY_USER);
}

fn apply_font_css(provider: &CssProvider, family: &str, size_px: i32) {
    let family = family.replace('\'', "").replace('"', "");
    // GtkSourceView's line-number gutter is a separate widget.  Styling only
    // `textview` leaves its numbers at the theme's default size, which makes
    // them collide with lines when the editor font is enlarged.
    let css = format!(
        "textview {{ font-family: '{family}', monospace; font-size: {size_px}px; }}\
         textview gutter, textview gutter line-numbers {{ \
             font-family: '{family}', monospace; font-size: {size_px}px; \
         }}"
    );
    provider.load_from_string(&css);
}

pub fn apply_look(ui: &crate::ui::Ui, look: &Look) {
    apply_look_editor(&ui.editor, look);
}

fn apply_look_editor(editor: &Editor, look: &Look) {
    *editor.edges.look.borrow_mut() = look.clone();
    {
        let mut h = editor.hier.borrow_mut();
        h.enabled = look.hierarchy;
        h.base = look.base_font;
        h.step = look.font_step;
        h.min = look.min_font;
    }
    apply_font_css(&editor.font_css, &look.font_family, look.base_font);
    let editor_color = apply_dark_scheme(&editor.buffer);
    paint_edges(&look.base_color, &editor_color);
    // force edge/margin recalculation next tick
    editor.view.set_top_margin(line_px(&editor.view) * look.top_lines.max(0));
    editor.view.set_bottom_margin(line_px(&editor.view) * look.bottom_lines.max(0));
    apply_hierarchy(editor);
}

fn watch_hierarchy(editor: &Editor) {
    let editor_clone = editor.clone();
    editor.buffer.connect_changed(move |_| {
        apply_hierarchy(&editor_clone);
    });
}

fn watch_checkpoint(editor: &Editor) {
    let editor_clone = editor.clone();
    editor.buffer.connect_changed(move |_| editor_clone.refresh_checkpoint_marks());
}

fn watch_checkpoint_tooltip(editor: &Editor) {
    editor.view.set_has_tooltip(true);
    let changes = editor.checkpoint_changes.clone();
    editor.view.connect_query_tooltip(move |view, x, y, _, tooltip| {
        let (bx, by) = view.window_to_buffer_coords(gtk4::TextWindowType::Widget, x, y);
        let Some(iter) = view.iter_at_location(bx, by) else { return false };
        let Some(change) = changes.borrow().get(&iter.line()).cloned() else { return false };
        let removed = if change.removed.is_empty() { "∅".to_string() } else { change.removed };
        let added = if change.added.is_empty() { "∅".to_string() } else { change.added };
        let removed = gtk4::glib::markup_escape_text(&removed);
        let added = gtk4::glib::markup_escape_text(&added);
        tooltip.set_markup(Some(&format!(
            "<span foreground=\"#f38ba8\">− {removed}</span>\n<span foreground=\"#a6e3a1\">+ {added}</span>"
        )));
        true
    });
}

fn apply_hierarchy(editor: &Editor) {
    let (enabled, base, step, min, applying) = {
        let h = editor.hier.borrow();
        (h.enabled, h.base, h.step, h.min, h.applying.clone())
    };
    if applying.get() { return; }
    applying.set(true);
    clear_size_tags(&editor.buffer);
    if enabled {
        apply_size_tags(&editor.buffer, base, step, min);
    }
    applying.set(false);
}

fn clear_size_tags(buffer: &Buffer) {
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    let table = buffer.tag_table();
    // remove a generous range; tags are named fsz-<line index>
    let max = buffer.line_count().max(0) as i32 + 500;
    for i in 0..max {
        let name = format!("fsz-{i}");
        if let Some(tag) = table.lookup(&name) {
            buffer.remove_tag(&tag, &start, &end);
        }
    }
}

fn apply_size_tags(buffer: &Buffer, base: i32, step: i32, min: i32) {
    let Some(text) = buffer_text(buffer) else { return };
    let table = buffer.tag_table();
    let mut level: i32 = 0;
    let mut line_start: usize = 0;
    let lines: Vec<&str> = text.split('\n').collect();
    for (idx, line) in lines.iter().enumerate() {
        let leading_closes = count_leading_closes(line);
        let level_before = (level - leading_closes).max(0);
        let depth = level_before;
        let size = (base - depth * step).max(min);
        let line_end = line_start + line.len();
        apply_line_tag(buffer, &table, idx as i32, line_start as i32, line_end as i32, size);
        // update level for next line: add opens, subtract closes (including leading)
        let opens = count_char(line, '{');
        let closes = count_char(line, '}');
        level = (level + opens - closes).max(0);
        line_start = line_end + 1; // +

        let _ = idx;
    }
}

fn buffer_text(buffer: &Buffer) -> Option<String> {
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    Some(buffer.text(&start, &end, true).to_string())
}

fn count_char(s: &str, c: char) -> i32 {
    s.chars().filter(|&x| x == c).count() as i32
}

fn count_leading_closes(line: &str) -> i32 {
    let mut n = 0;
    for ch in line.chars() {
        if ch.is_whitespace() { continue; }
        if ch == '}' { n += 1; continue; }
        break;
    }
    n
}

fn apply_line_tag(buffer: &Buffer, table: &gtk4::TextTagTable, idx: i32, start_off: i32, end_off: i32, size_px: i32) {
    let name = format!("fsz-{idx}");
    let tag = match table.lookup(&name) {
        Some(t) => t,
        None => {
            let t = gtk4::TextTag::new(Some(&name));
            table.add(&t);
            t
        }
    };
    // Pango units (SCALE = 1024). This sets absolute size in pango units.
    tag.set_size(size_px * gtk4::pango::SCALE);
    let start = buffer.iter_at_offset(char_offset_for_byte(buffer, start_off));
    let end = buffer.iter_at_offset(char_offset_for_byte(buffer, end_off));
    buffer.apply_tag(&tag, &start, &end);
}

/// Convert a byte-ish offset (we tracked chars by len() of &str slices in bytes) to char offset.
fn char_offset_for_byte(buffer: &Buffer, byte_off: i32) -> i32 {
    // Walk: get text up to byte_off and count chars. Simpler: clamp by char count.
    // Since we built offsets from Rust str byte lengths, map via text.
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    let text = buffer.text(&start, &end, true);
    let bytes = text.as_str().as_bytes();
    let b = (byte_off.max(0) as usize).min(bytes.len());
    // ensure char boundary
    let mut b2 = b;
    while b2 > 0 && !text.is_char_boundary(b2) { b2 -= 1; }
    text[..b2].chars().count() as i32
}
