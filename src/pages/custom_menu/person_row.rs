use crate::components::custom_ui::path_icon::{Icon, path_icon};
use crate::components::custom_ui::person_details::{friendship_button, profile_page, show_details};
use crate::components::custom_ui::remote_picture::remote_picture;
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{icon_button, label, open_page};
use crate::state::{AppState, Person};
use adw::prelude::*;
use gtk::glib;

const ROW_HEIGHT: f64 = 34.5;
const HEADSHOT: f64 = 22.0;
const BACKDROP: f64 = 62.0;
const BACKDROP_START: f64 = 87.0;
const ICON: f64 = 10.5;

pub fn person_row(state: &AppState, person: &Person, units: Units) -> gtk::Overlay {
    let (row, controls) = row_frame(person, units);
    controls.append(&look_button(state, person, units));

    let report = icon_button(
        Icon::Report,
        units.px(ICON),
        "Report or block on Roblox",
        "report",
    );
    let page = profile_page(person);
    report.connect_clicked(move |button| open_page(button, &page));
    controls.append(&report);
    controls.append(&friendship_button(state, person, units.px(ICON)));
    row
}

pub fn look_button(state: &AppState, person: &Person, units: Units) -> gtk::Button {
    let look = icon_button(
        Icon::Binoculars,
        units.px(ICON),
        &format!("Look at {}", person.display_name),
        "square",
    );
    let person = person.clone();
    look.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| show_details(button, &state, &person)
    ));
    look
}

pub fn row_frame(person: &Person, units: Units) -> (gtk::Overlay, gtk::Box) {
    let names = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .css_classes(["names"])
        .build();
    let title = gtk::Box::new(gtk::Orientation::Horizontal, units.px(3.0));
    title.append(&label(&person.display_name, "display-name"));
    if person.is_verified {
        let badge = path_icon(Icon::Verified, units.px(7.5));
        badge.add_css_class("verified");
        title.append(&badge);
    }
    names.append(&title);
    if !person.name.is_empty() {
        names.append(&label(&format!("@{}", person.name), "handle"));
    }

    let controls = gtk::Box::builder()
        .hexpand(true)
        .halign(gtk::Align::End)
        .css_classes(["controls"])
        .build();
    let content = gtk::Box::builder()
        .height_request(units.px(ROW_HEIGHT))
        .css_classes(["person-content"])
        .build();
    content.append(&remote_picture(
        &person.headshot_url,
        units.px(HEADSHOT),
        units.px(HEADSHOT),
        "headshot",
    ));
    content.append(&names);
    content.append(&controls);

    let backdrop = remote_picture(
        &person.avatar_url,
        units.px(BACKDROP),
        units.px(BACKDROP),
        "backdrop",
    );
    backdrop.set_halign(gtk::Align::Start);
    backdrop.set_valign(gtk::Align::Start);
    backdrop.set_margin_start(units.px(BACKDROP_START));
    backdrop.set_can_target(false);

    let row = gtk::Overlay::builder()
        .child(&gtk::Box::builder().css_classes(["row-fill"]).build())
        .overflow(gtk::Overflow::Hidden)
        .css_classes(["person"])
        .build();
    row.add_overlay(&backdrop);
    row.add_overlay(&content);
    row.set_measure_overlay(&content, true);
    (row, controls)
}
