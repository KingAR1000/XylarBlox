use super::person_row::person_row;
use super::volume::{Controls, own_row};
use super::{column, page};
use crate::backend::{SoundChange, roblox_web};
use crate::components::custom_ui::path_icon::{Icon, path_icon};
use crate::components::custom_ui::sign_in_prompt::sign_in_prompt;
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{clear, follow_while_alive, label, say, while_shown};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use std::time::Duration;

const PEOPLE_REFRESH: Duration = Duration::from_secs(45);
const SOUND_REFRESH: Duration = Duration::from_secs(2);

pub fn people(state: &AppState, units: Units) -> gtk::Widget {
    let (invite, _) = wide_button(Icon::Pawn, "Invite Friends", units);
    invite.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            button
                .clipboard()
                .set_text(&state.current_server().invite_link());
            say(button, "Invite link copied. Send it to a friend");
        }
    ));
    follow_while_alive(&invite, state, &["current-server"], |button, state| {
        let is_joined = state.current_server().is_joined();
        button.set_sensitive(is_joined);
        button.set_tooltip_text(Some(if is_joined {
            "Copy a link to the server you're in"
        } else {
            "Join a game to invite friends"
        }));
    });

    let (mute, mute_label) = wide_button(Icon::Headphones, "Mute All", units);
    let actions = gtk::Box::builder()
        .homogeneous(true)
        .css_classes(["actions"])
        .build();
    actions.append(&invite);
    actions.append(&mute);

    let controls = Controls::new(units);
    mute.connect_clicked(glib::clone!(
        #[strong]
        controls,
        move |_| controls.change(SoundChange::Mute(!controls.sound().is_muted))
    ));
    controls.connect_changed(glib::clone!(
        #[weak]
        mute,
        #[weak]
        mute_label,
        move |sound| {
            mute.set_sensitive(sound.volume_percent.is_some());
            mute.set_tooltip_text(Some(if sound.volume_percent.is_some() {
                "Silences everything Roblox plays"
            } else {
                "Roblox isn't playing any sound"
            }));
            mute_label.set_label(if sound.is_muted {
                "Unmute All"
            } else {
                "Mute All"
            });
        }
    ));

    let rows = column();
    let content = column();
    content.append(&actions);
    content.append(&rows);

    let controls = Rc::new(controls);
    follow_while_alive(
        &rows,
        state,
        &["roblox-people"],
        glib::clone!(
            #[strong]
            controls,
            move |rows, state| show_people(rows, state, &controls, units)
        ),
    );
    while_shown(&content, SOUND_REFRESH, move || controls.refresh());
    while_shown(
        &rows,
        PEOPLE_REFRESH,
        glib::clone!(
            #[strong]
            state,
            move || roblox_web::refresh_people(&state)
        ),
    );
    page(&content).upcast()
}

fn show_people(rows: &gtk::Box, state: &AppState, controls: &Controls, units: Units) {
    clear(rows);
    let people = state.roblox_people();
    rows.append(&own_row(state, &people.me, controls, units));
    if !people.is_loaded() {
        rows.append(&sign_in_prompt(state));
        return;
    }
    for person in people.requests.iter().chain(&people.friends) {
        rows.append(&person_row(state, person, units));
    }
    let hidden = people.friend_count.saturating_sub(people.friends.len());
    if hidden > 0 {
        rows.append(&label(
            &format!("{hidden} more friends are offline"),
            "footnote",
        ));
    }
}

fn wide_button(icon: Icon, text: &str, units: Units) -> (gtk::Button, gtk::Label) {
    let text = label(text, "action-label");
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    content.append(&path_icon(icon, units.px(13.0)));
    content.append(&text);
    let button = gtk::Button::builder()
        .child(&content)
        .css_classes(["wide-action"])
        .build();
    (button, text)
}
