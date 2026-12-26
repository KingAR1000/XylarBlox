mod captures;
mod help;
mod people;
mod person_row;
mod report;
mod settings;
mod volume;

use crate::components::custom_ui::label;
use crate::components::custom_ui::path_icon::{Icon, path_icon};
use crate::components::custom_ui::units::Units;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

pub const REFERENCE_WIDTH: f64 = 468.0;
pub const REFERENCE_HEIGHT: f64 = 361.0;

type Tab = (&'static str, Icon, fn(&AppState, Units) -> gtk::Widget);

const TABS: [Tab; 5] = [
    ("People", Icon::People, people::people),
    ("Settings", Icon::GearOutline, settings::settings),
    ("Captures", Icon::Camera, captures::captures),
    ("Report", Icon::Flag, report::report),
    ("Help", Icon::Question, help::help),
];

pub fn custom_menu(state: &AppState, units: Units) -> gtk::Widget {
    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::SlideLeftRight)
        .transition_duration(180)
        .vexpand(true)
        .build();
    let tabs = gtk::Box::builder()
        .homogeneous(true)
        .css_classes(["tabs"])
        .build();

    let mut first_tab: Option<gtk::ToggleButton> = None;
    for (name, icon, content) in TABS {
        stack.add_named(&content(state, units), Some(name));
        let tab_content = gtk::Box::builder().halign(gtk::Align::Center).build();
        tab_content.append(&path_icon(icon, units.px(14.0)));
        tab_content.append(&label(name, "tab-label"));
        let tab = gtk::ToggleButton::builder()
            .child(&tab_content)
            .css_classes(["tab"])
            .build();
        tab.connect_toggled(glib::clone!(
            #[weak]
            stack,
            move |tab| {
                if tab.is_active() {
                    stack.set_visible_child_name(name);
                }
            }
        ));
        match &first_tab {
            Some(first_tab) => tab.set_group(Some(first_tab)),
            None => {
                tab.set_active(true);
                first_tab = Some(tab.clone());
            }
        }
        tabs.append(&tab);
    }

    let menu = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["menu"])
        .build();
    menu.append(&tabs);
    menu.append(&stack);
    menu.upcast()
}

fn page(content: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .overlay_scrolling(false)
        .child(content)
        .vexpand(true)
        .css_classes(["page"])
        .build()
}

fn column() -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["column"])
        .build()
}
