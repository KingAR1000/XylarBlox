use crate::state::AppState;
use gtk::glib;
use gtk::prelude::*;

pub fn download_bar(state: &AppState, open_downloads: impl Fn() + 'static) -> gtk::Revealer {
    let name = gtk::Label::builder()
        .halign(gtk::Align::Start)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let percent = gtk::Label::builder().css_classes(["numeric"]).build();
    let texts = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    texts.append(&name);
    texts.append(&percent);
    let progress = gtk::ProgressBar::new();
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .width_request(420)
        .build();
    content.append(&texts);
    content.append(&progress);
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["flat", "download-bar"])
        .halign(gtk::Align::Center)
        .build();
    button.connect_clicked(move |_| open_downloads());
    let revealer = gtk::Revealer::builder()
        .child(&button)
        .transition_type(gtk::RevealerTransitionType::SlideUp)
        .build();

    state.follow_properties(
        &["transfer-name", "transfer-done", "transfer-size"],
        glib::clone!(
            #[weak]
            revealer,
            move |state| {
                let transfer = state.transfer_name();
                revealer.set_reveal_child(!transfer.is_empty());
                if !transfer.is_empty() {
                    let fraction = state.transfer_fraction();
                    name.set_label(&transfer);
                    percent.set_label(&format!("{:.0}%", fraction * 100.0));
                    progress.set_fraction(fraction);
                }
            }
        ),
    );
    revealer
}
