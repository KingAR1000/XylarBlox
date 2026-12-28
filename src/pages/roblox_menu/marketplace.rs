use super::cards::{card, grid};
use super::section::Section;
use super::sidebar::with_thousands;
use super::{column, scrolling, search_entry};
use crate::backend::roblox_web::marketplace::{self, Offer};
use crate::components::custom_ui::{message, open_page};
use crate::localization::{tr, tr_format};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

pub fn marketplace(state: &AppState) -> gtk::Widget {
    let section = Section::new();
    show_offers(&section, state, "");
    let search = search_entry(
        tr("Search the Marketplace"),
        glib::clone!(
            #[strong]
            state,
            #[strong]
            section,
            move |text| show_offers(&section, &state, text)
        ),
    );
    let content = column();
    content.append(&search);
    content.append(&scrolling(&section.content));
    content.upcast()
}

fn show_offers(section: &Section, state: &AppState, text: &str) {
    let text = text.to_owned();
    let state = state.clone();
    section.fill(
        move || marketplace::search(&text),
        move |content, offers| {
            if offers.is_empty() {
                content.append(&message(tr("Nothing found.")));
                return;
            }
            content.append(&grid(offers.iter().map(|offer| {
                let card = card(&state, &offer.picture_url, &offer.name, Some(&price(offer)));
                let page = offer.page();
                card.button.set_tooltip_text(Some(&tr_format!(
                    "{item}\nOpens on roblox.com, where you can buy it",
                    item = offer.name
                )));
                card.button
                    .connect_clicked(move |button| open_page(button, &page));
                card
            })));
        },
    );
}

fn price(offer: &Offer) -> String {
    match offer.price {
        Some(0) => tr("Free").to_owned(),
        Some(price) => format!("{} Robux", with_thousands(price)),
        None => tr("Not for sale").to_owned(),
    }
}
