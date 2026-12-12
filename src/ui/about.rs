use adw::prelude::*;

use crate::i18n::Language;

#[allow(deprecated)]
pub fn show_about_window(parent: &adw::ApplicationWindow, lang: Language) {
    let s = lang.strings();
    let about = adw::AboutWindow::builder()
        .transient_for(parent)
        .application_name("Moondrop Dawn Pro Control")
        .application_icon("moondrop")
        .developer_name("Shay Power & Open Source Contributors")
        .version(env!("CARGO_PKG_VERSION"))
        .copyright("© 2024-2026 Open Source Community")
        .website("https://github.com/shaypower/DawnPro-GUI")
        .issue_url("https://github.com/shaypower/DawnPro-GUI/issues")
        .comments(s.about_comments)
        .license_type(gtk::License::MitX11)
        .build();

    about.present();
}
