use super::UNITS;
use crate::components::custom_ui::path_icon::{Icon, path_icon};
use crate::components::custom_ui::remote_picture::{RemotePicture, remote_picture};
use crate::components::custom_ui::{follow_while_alive, label};
use crate::state::AppState;
use adw::prelude::*;

const CARD: f64 = 115.0;
const LARGE_CARD: f64 = 160.0;
const GAP: f64 = 7.5;
const MOST_IN_A_LINE: u32 = 30;

pub struct Card {
    pub button: gtk::Button,
    pub picture: RemotePicture,
}

pub fn grid(cards: impl IntoIterator<Item = Card>) -> gtk::FlowBox {
    let grid = gtk::FlowBox::builder()
        .homogeneous(true)
        .selection_mode(gtk::SelectionMode::None)
        .max_children_per_line(MOST_IN_A_LINE)
        .column_spacing(UNITS.px(GAP) as u32)
        .row_spacing(UNITS.px(GAP) as u32)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .css_classes(["cards"])
        .build();
    for card in cards {
        grid.append(&card.button);
    }
    let mut child = grid.first_child();
    while let Some(current) = child {
        current.set_focusable(false);
        child = current.next_sibling();
    }
    grid
}

pub fn card(state: &AppState, picture_url: &str, title: &str, detail: Option<&str>) -> Card {
    let picture = remote_picture(picture_url, 0, 0, "card-picture");
    let check = path_icon(Icon::Check, UNITS.px(7.5));
    check.set_halign(gtk::Align::End);
    check.set_valign(gtk::Align::Start);
    check.add_css_class("check");
    let frame = gtk::Overlay::builder()
        .child(&picture)
        .css_classes(["card-frame"])
        .build();
    frame.add_overlay(&check);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&frame);
    let title_label = label(title, "card-title");
    title_label.set_max_width_chars(1);
    title_label.set_hexpand(true);
    content.append(&title_label);
    if let Some(detail) = detail {
        let detail = label(detail, "card-detail");
        detail.set_max_width_chars(1);
        detail.set_hexpand(true);
        content.append(&detail);
    }
    let button = gtk::Button::builder()
        .child(&content)
        .tooltip_text(title)
        .css_classes(["item"])
        .valign(gtk::Align::Start)
        .build();
    follow_while_alive(
        &picture,
        state,
        &["custom-ui-large-cards"],
        |picture, state| {
            let size = UNITS.px(if state.custom_ui_large_cards() {
                LARGE_CARD
            } else {
                CARD
            });
            picture.set_size(size, size);
        },
    );
    Card { button, picture }
}
