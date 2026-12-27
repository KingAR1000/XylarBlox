use adw::prelude::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const COMMENTS: &str = if cfg!(windows) {
    "A launcher for Roblox Player and Studio, with mods, FastFlags and server history."
} else {
    "Roblox Player and Studio for Linux, powered by the macOS client and Rosemary."
};

pub fn show_about(parent: &impl IsA<gtk::Widget>) {
    let dialog = adw::AboutDialog::builder()
        .application_name("XylarBlox")
        .application_icon(crate::APP_ID)
        .developer_name("XylarBlox")
        .version(VERSION)
        .license_type(gtk::License::Gpl30Only)
        .comments(COMMENTS)
        .build();
    dialog.present(Some(parent));
}
