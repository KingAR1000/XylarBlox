use super::bound_rows::number_entry;
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const WIDEST_NUMBER: i32 = 6;

pub struct Resolution {
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
}

pub fn resolution_row(
    state: &AppState,
    title: &str,
    [width_property, height_property]: [&'static str; 2],
    when_empty: [&str; 2],
    presets: &[Resolution],
) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).build();
    let width = number_entry(state, width_property, when_empty[0]);
    let height = number_entry(state, height_property, when_empty[1]);
    for (entry, name) in [(&width, tr("Width")), (&height, tr("Height"))] {
        entry.set_width_chars(WIDEST_NUMBER);
        entry.set_max_width_chars(WIDEST_NUMBER);
        entry.set_tooltip_text(Some(name));
    }
    row.add_suffix(&width);
    row.add_suffix(&gtk::Label::new(Some("×")));
    row.add_suffix(&height);
    row.add_suffix(&presets_button(
        state,
        [width_property, height_property],
        presets,
    ));
    row
}

fn presets_button(
    state: &AppState,
    [width_property, height_property]: [&'static str; 2],
    presets: &[Resolution],
) -> gtk::MenuButton {
    let choices = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let popover = gtk::Popover::builder().child(&choices).build();
    for &Resolution {
        label,
        width,
        height,
    } in presets
    {
        let choice = gtk::Button::builder()
            .label(label)
            .css_classes(["flat"])
            .build();
        choice.connect_clicked(glib::clone!(
            #[weak]
            state,
            #[weak]
            popover,
            move |_| {
                state.set_property(width_property, width);
                state.set_property(height_property, height);
                popover.popdown();
            }
        ));
        choices.append(&choice);
    }
    gtk::MenuButton::builder()
        .popover(&popover)
        .tooltip_text(tr("Common sizes"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build()
}
