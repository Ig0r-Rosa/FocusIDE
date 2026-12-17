//! Janela principal. Abre no tamanho normal.

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider};

use crate::shell;

const STYLE: &str = include_str!("style.css");

pub fn run() {
    let app = Application::builder()
        .application_id("com.focuside.FocusIDE")
        .flags(gtk4::gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_activate(open_window);
    app.connect_open(|app, files, _| {
        let window = ensure_window(app);
        for file in files {
            let Some(path) = file.path() else { continue };
            if path.is_dir() {
                if let Some(path) = path.to_str() {
                    app.activate_action("open-project", Some(&path.to_variant()));
                }
            }
        }
        window.present();
    });
    app.run();
}

fn open_window(app: &Application) {
    ensure_window(app).present();
}

fn ensure_window(app: &Application) -> ApplicationWindow {
    if let Some(window) = app
        .windows()
        .into_iter()
        .find_map(|window| window.downcast::<ApplicationWindow>().ok())
    {
        return window;
    }
    load_style();
    build_window(app)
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
