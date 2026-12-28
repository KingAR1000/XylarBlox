use crate::localization::tr;
use adw::prelude::*;
use gtk::glib;

pub fn display_group() -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Displays"))
        .build();
    let content = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    group.add(&content);
    if let Some(display) = gtk::gdk::Display::default() {
        let monitors = display.monitors();
        refresh_displays(&content, &monitors);
        monitors.connect_items_changed(glib::clone!(
            #[weak]
            content,
            move |monitors, _, _, _| {
                refresh_displays(&content, monitors);
            }
        ));
    }
    group
}

fn refresh_displays(content: &gtk::ListBox, monitors: &gtk::gio::ListModel) {
    while let Some(child) = content.first_child() {
        content.remove(&child);
    }
    for monitor in monitors.iter::<gtk::gdk::Monitor>().flatten() {
        let row = adw::ActionRow::builder()
            .title(monitor.model().as_deref().unwrap_or(tr("Display")))
            .build();
        monitor
            .bind_property("refresh-rate", &row, "subtitle")
            .transform_to(|_, rate: i32| {
                Some(crate::fps::refresh_hz(rate).map_or_else(
                    || tr("Refresh rate unavailable").to_owned(),
                    |hz| format!("{hz:.2} Hz"),
                ))
            })
            .sync_create()
            .build();
        content.append(&row);
    }
}
