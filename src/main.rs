mod config;
mod device;
mod i18n;
mod ui;

use adw::prelude::*;
use gtk::gdk;
use gtk::glib;

use crate::config::AppConfig;
use crate::ui::window::build_window;

const APP_ID: &str = "com.moondrop.dawnpro";
const STYLE_CSS: &str = include_str!("../assets/style.css");

fn load_embedded_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(STYLE_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn main() -> glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|app| {
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
        load_embedded_css();

        if let Some(win) = app.active_window() {
            win.present();
            return;
        }

        let config = AppConfig::load_default_location();
        let window = build_window(app, config);
        window.present();
    });

    app.run()
}
