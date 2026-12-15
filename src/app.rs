//! Janela principal. Abre no tamanho normal.

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider};

use crate::shell;

const STYLE: &str = include_str!("style.css");

pub fn run() {
    let app = Application::builder()
        .application_id("com.focuside.FocusIDE")
        .build();
    app.connect_activate(open_window);
    app.run();
}

fn open_window(app: &Application) {
    load_style();
    build_window(app).present();
}

fn build_window(app: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("FocusIDE")
        .default_width(1100)
        .default_height(700)
        .build();
    window.unmaximize();
    window.set_child(Some(&shell::mount(&window)));
    window
}

fn load_style() {
    let css = CssProvider::new();
    css.load_from_string(STYLE);
    let Some(display) = gtk4::gdk::Display::default() else {
        return;
    };
    gtk4::style_context_add_provider_for_display(
        &display,
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
