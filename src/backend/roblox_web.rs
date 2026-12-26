pub mod avatar;
pub mod experiences;
pub mod images;
pub mod marketplace;
pub mod people;
mod request;
mod session;
mod thumbnails;

pub use session::Session;

use super::background::run_quietly;
use super::{account, prefix};
use crate::state::{AppState, RobloxPeople};
use std::cell::Cell;

thread_local! {
    static PEOPLE_ARE_LOADING: Cell<bool> = const { Cell::new(false) };
}

pub fn session(state: &AppState) -> Option<Session> {
    if !state.custom_ui() || !state.custom_ui_sign_in() {
        return None;
    }
    prefix::directory_for(&state.prefix())
        .and_then(|prefix_directory| account::session_cookie(&prefix_directory))
        .and_then(Session::new)
}

pub fn ask<T: Send + 'static>(
    question: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
    when_answered: impl FnOnce(anyhow::Result<T>) + 'static,
) {
    run_quietly(question, when_answered);
}

pub fn refresh_people(state: &AppState) {
    let Some(session) = session(state) else {
        state.set_roblox_people(RobloxPeople::default());
        state.set_roblox_people_problem("");
        return;
    };
    if PEOPLE_ARE_LOADING.replace(true) {
        return;
    }
    let state = state.clone();
    run_quietly(
        move || people::load(&session),
        move |people| {
            PEOPLE_ARE_LOADING.set(false);
            if self::session(&state).is_none() {
                state.set_roblox_people(RobloxPeople::default());
                return;
            }
            match people {
                Ok(people) => {
                    state.set_roblox_people_problem("");
                    if state.roblox_people() != people {
                        state.set_roblox_people(people);
                    }
                }
                Err(error) => state.set_roblox_people_problem(format!("{error:#}")),
            }
        },
    );
}
