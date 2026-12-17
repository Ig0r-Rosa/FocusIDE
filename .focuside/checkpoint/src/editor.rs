//! Editor de texto, margem lateral e espaço no topo.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use gtk4::glib::ControlFlow;
use gtk4::prelude::*;
use gtk4::{Align, Box, CssProvider, Label, Orientation, ScrolledWindow, Stack};
use sourceview5::prelude::*;
use sourceview5::{Buffer, LanguageManager, View};
use webkit6::prelude::*;

use crate::config::{self, Look};

#[derive(Clone)]
pub struct Editor {
    pub widget: Box,
    pub view: View,
    markdown_preview: webkit6::WebView,
    source_stack: Stack,
    cursor_status: Label,
    markdown_mode: Cell<bool>,
    html_preview: Cell<bool>,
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
    let markdown_preview = webkit6::WebView::new();
    markdown_preview.connect_context_menu(|_, _, _| true);
    markdown_preview.connect_decide_policy(|view, decision, decision_type| {
        if decision_type != webkit6::PolicyDecisionType::NavigationAction {
            return false;
        }
        let Some(navigation) = decision.downcast_ref::<webkit6::NavigationPolicyDecision>() else {
            return false;
        };
        let Some(mut action) = navigation.navigation_action() else {
            return false;
        };
        if action.navigation_type() != webkit6::NavigationType::LinkClicked {
            return false;
        }
        let Some(request) = action.request() else {
            return false;
        };
        let Some(uri) = request.uri() else {
            return false;
        };

        // Keep in-document fragment navigation inside the preview.
        let is_fragment = uri.starts_with('#')
            || (uri.contains('#')
                && view.uri().as_deref().is_some_and(|current| {
                    uri.split('#').next() == Some(current.split('#').next().unwrap_or(current))
                }));
        if is_fragment {
            navigation.use_();
        } else {
            navigation.ignore();
            let _ = gtk4::gio::AppInfo::launch_default_for_uri(
                uri.as_str(),
                None::<&gtk4::gio::AppLaunchContext>,
            );
        }
        true
    });
    markdown_preview.set_vexpand(true);
    markdown_preview.set_hexpand(true);
    let (row, buffer, view, edges, source_stack) = source_area(look.clone(), &markdown_preview);
    let cursor_status = cursor_bar(&buffer);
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
        markdown_preview,
        source_stack,
        cursor_status: cursor_status.clone(),
        markdown_mode: Cell::new(false),
        html_preview: Cell::new(false),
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
    column.append(&cursor_status);
    apply_look_editor(&editor, &look);
    watch_hierarchy(&editor);
    watch_checkpoint(&editor);
    watch_checkpoint_tooltip(&editor);
    editor
}

impl Editor {
    pub fn set_markdown_preview(&self, path: &Path, enabled: bool) {
        self.html_preview.set(false);
        self.markdown_mode.set(enabled);
        self.edges.left.set_visible(true);
        self.edges.right.set_visible(true);
        if enabled {
            let mut html = String::new();
            let markdown = self.text();
            let options = pulldown_cmark::Options::ENABLE_TABLES
                | pulldown_cmark::Options::ENABLE_STRIKETHROUGH
                | pulldown_cmark::Options::ENABLE_TASKLISTS
                | pulldown_cmark::Options::ENABLE_FOOTNOTES;
            let parser = pulldown_cmark::Parser::new_ext(&markdown, options);
            pulldown_cmark::html::push_html(&mut html, parser);
            add_markdown_heading_ids(&mut html, &markdown, options);
            let mut base_uri = path
                .parent()
                .map(|parent| gtk4::gio::File::for_path(parent).uri().to_string());
            if let Some(uri) = base_uri.as_mut() {
                if !uri.ends_with('/') {
                    uri.push('/');
                }
            }
            let page = markdown_page(
                &html,
                self.view.top_margin(),
                self.view.bottom_margin(),
            );
            self.markdown_preview.load_html(&page, base_uri.as_deref());
            self.cursor_status.set_visible(false);
            self.source_stack.set_visible_child_name("markdown");
        } else {
            self.cursor_status.set_visible(true);
            self.source_stack.set_visible_child_name("source");
            self.view.grab_focus();
        }
    }

    pub fn is_markdown_preview(&self) -> bool {
        self.markdown_mode.get()
    }

    pub fn is_html_preview(&self) -> bool {
        self.html_preview.get()
    }

    pub fn set_html_preview(&self, path: &Path, enabled: bool) {
        self.markdown_mode.set(false);
        self.html_preview.set(enabled);
        if enabled {
            self.markdown_preview
                .load_uri(&gtk4::gio::File::for_path(path).uri().to_string());
            self.cursor_status.set_visible(false);
            self.source_stack.set_visible_child_name("markdown");
            self.edges.left.set_visible(false);
            self.edges.right.set_visible(false);
        } else {
            self.source_stack.set_visible_child_name("source");
            self.cursor_status.set_visible(true);
            self.view.grab_focus();
            self.edges.left.set_visible(true);
            self.edges.right.set_visible(true);
        }
    }

    pub fn refresh_markdown_preview(&self) {
        if !self.markdown_mode.get() {
            return;
        }
        if let Some(path) = self.current_file.borrow().clone() {
            self.set_markdown_preview(&path, true);
        }
    }

    pub fn load(&self, path: &Path) -> std::io::Result<()> {
        self.load_with_focus(path, true)
    }

    pub fn load_without_focus(&self, path: &Path) -> std::io::Result<()> {
        self.load_with_focus(path, false)
    }

    fn load_with_focus(&self, path: &Path, focus_editor: bool) -> std::io::Result<()> {
        let text = std::fs::read_to_string(path)?;
        self.load_text(path, &text);
        if focus_editor {
            self.view.grab_focus();
        }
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

fn add_markdown_heading_ids(
    html: &mut String,
    markdown: &str,
    options: pulldown_cmark::Options,
) {
    use pulldown_cmark::{Event, Tag, TagEnd};

    let mut headings = Vec::new();
    let mut current: Option<(u8, String)> = None;
    for event in pulldown_cmark::Parser::new_ext(markdown, options) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current = Some((level as u8, String::new()));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, title)) = current.as_mut() {
                    title.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, title)) = current.take() {
                    headings.push((level, heading_slug(&title)));
                }
            }
            _ => {}
        }
    }

    let mut used = std::collections::HashMap::<String, usize>::new();
    let mut search_from = 0;
    for (level, slug) in headings {
        let count = used.entry(slug.clone()).or_default();
        let id = if *count == 0 {
            slug
        } else {
            format!("{slug}-{}", *count)
        };
        *count += 1;

        let opening = format!("<h{level}>");
        if let Some(relative) = html[search_from..].find(&opening) {
            let start = search_from + relative;
            let replacement = format!("<h{level} id=\"{id}\">");
            html.replace_range(start..start + opening.len(), &replacement);
            search_from = start + replacement.len();
        }
    }
}

fn heading_slug(title: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for character in title.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() || character == '_' || character == '-' {
            if pending_dash && !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(character);
        } else if character.is_whitespace() {
            pending_dash = true;
        }
    }
    slug
}

fn markdown_page(content: &str, top: i32, bottom: i32) -> String {
    let (background, foreground, heading, code_background, subtle) =
        ("#1d1d20", "#cdd6f4", "#e4e4ec", "#11111b", "rgba(205,214,244,.16)");
    format!(
        r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
* {{ box-sizing: border-box; }}
*:focus {{ outline: none; }}
html, body {{ min-height: 100%; background: {background}; }}
body {{ margin: 0; color: {foreground}; font: 16px/1.75 system-ui, sans-serif; }}
main {{ max-width: 1040px; min-height: 100vh; margin: 0 auto; padding: {top}px 0 {bottom}px; background: {background}; }}
h1,h2,h3,h4 {{ color: {heading}; line-height: 1.28; margin: 1.7em 0 .65em; }}
h1 {{ margin-top: 0; font-size: 2.35em; }}
h2 {{ padding-bottom: .3em; border-bottom: 1px solid {subtle}; }}
p, ul, ol, blockquote {{ margin: 0 0 1.15em; }}
a {{ color: #89b4fa; background: transparent; }}
a:focus, a:active {{ outline: none; background: transparent; }}
img {{ display: block; max-width: 100%; height: auto; margin: 1.5em auto; border-radius: 5px; }}
pre {{ overflow-x: auto; padding: 18px 20px; border-radius: 8px; background: {code_background}; color: {foreground}; }}
code {{ font-family: ui-monospace, monospace; }}
:not(pre) > code {{ padding: .15em .35em; border-radius: 4px; background: {code_background}; }}
blockquote {{ margin-left: 0; padding: .1em 1.1em; color: {foreground}; border-left: 4px solid #89b4fa; }}
table {{ width: 100%; margin: 1.5em 0; border-collapse: collapse; }}
th, td {{ padding: 8px 12px; border: 1px solid {subtle}; text-align: left; }}
th {{ background: {code_background}; }}
hr {{ border: 0; border-top: 1px solid {subtle}; margin: 2em 0; }}
@media (max-width: 700px) {{ main {{ padding-left: 20px; padding-right: 20px; }} }}
</style></head><body><main>{content}</main></body></html>"#
    )
}

fn source_area(look: Look, markdown_preview: &webkit6::WebView) -> (Box, Buffer, View, Rc<Edges>, Stack) {
    let buffer = Buffer::new(None);
    buffer.set_highlight_syntax(true);
    let (editor_color, text_color) = apply_color_scheme(&buffer);
    paint_edges(&look.base_color, &editor_color, &text_color);
    let view = View::with_buffer(&buffer);
    tune_view(&view);
    let edges = edges(look);
    let (row, stack) = edge_row(&edges, &view, markdown_preview);
    watch_edges(&row, &edges, &view);
    (row, buffer, view, edges, stack)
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

fn edge_row(edges: &Edges, view: &View, markdown_preview: &webkit6::WebView) -> (Box, Stack) {
    let row = Box::new(Orientation::Horizontal, 0);
    row.set_vexpand(true);
    row.append(&edges.left);
    let stack = Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk4::StackTransitionType::None);
    stack.add_named(&scroll(view), Some("source"));
    stack.add_named(markdown_preview, Some("markdown"));
    stack.set_visible_child_name("source");
    row.append(&stack);
    row.append(&edges.right);
    (row, stack)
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
fn apply_color_scheme(buffer: &Buffer) -> (String, String) {
    let manager = sourceview5::StyleSchemeManager::default();
    for name in ["Adwaita-dark", "classic-dark", "oblivion"] {
        if let Some(scheme) = manager.scheme(name) {
            buffer.set_style_scheme(Some(&scheme));
            let background = scheme_color(&scheme);
            let foreground = scheme
                .style("text")
                .and_then(|style| style.foreground())
                .map(|color| color.to_string())
                .filter(|color| safe_color(color))
                .unwrap_or_else(|| "#cdd6f4".into());
            return (background, foreground);
        }
    }
    ("#1d1d20".into(), "#cdd6f4".into())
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
fn paint_edges(base: &str, editor: &str, text: &str) {
    let left_gradient = edge_gradient(base, editor, "to right");
    let right_gradient = edge_gradient(base, editor, "to left");
    let css = format!(
        "window {{ background-color: {base}; }}\
         .topbar {{ background-color: {base}; }}\
         .footer {{ background-color: {base}; }}\
         .browser, .center-card, .settings-panel {{ \
             background-color: {base}; color: #cdd6f4; \
         }}\
         popover {{ background-color: transparent; box-shadow: none; }}\
         popover > contents {{ background-color: #000000; color: #cdd6f4; border-radius: 10px; }}\
         textview {{ background-color: {editor}; color: {text}; }}\
         .edge-left {{ background-color: {editor}; background-image: {left_gradient}; }}\
         .edge-right {{ background-color: {editor}; background-image: {right_gradient}; }}\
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

fn edge_gradient(base: &str, editor: &str, direction: &str) -> String {
    let (Ok(start), Ok(end)) = (
        gtk4::gdk::RGBA::parse(base),
        gtk4::gdk::RGBA::parse(editor),
    ) else {
        return format!("linear-gradient({direction}, {base}, {editor})");
    };
    let blend = |amount: f32| {
        gtk4::gdk::RGBA::new(
            start.red() + (end.red() - start.red()) * amount,
            start.green() + (end.green() - start.green()) * amount,
            start.blue() + (end.blue() - start.blue()) * amount,
            start.alpha() + (end.alpha() - start.alpha()) * amount,
        )
        .to_string()
    };
    let near = blend(0.84);
    let almost = blend(0.9775);
    format!(
        "linear-gradient({direction}, {base} 0%, {near} 60%, {almost} 85%, {editor} 100%)"
    )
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
    let (editor_color, text_color) = apply_color_scheme(&editor.buffer);
    paint_edges(&look.base_color, &editor_color, &text_color);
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
