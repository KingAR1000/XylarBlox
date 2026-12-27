use super::bound_rows::{choice_row, named_choice_row, switch_row};
use super::controller_access::controller_access_row;
use super::mangohud::mangohud_row;
use crate::backend;
use crate::state::{
    AppState, CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar,
    USE_MONITOR_REFRESH_RATE,
};
use adw::prelude::*;

pub fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let renderer_row = choice_row::<Renderer>(state, "renderer", "Renderer");

    state
        .bind_property("vr", &renderer_row, "sensitive")
        .invert_boolean()
        .sync_create()
        .build();

    state
        .bind_property("vr", &renderer_row, "subtitle")
        .transform_to(|_, vr: bool| Some(renderer_subtitle(vr)))
        .sync_create()
        .build();

    let gpu_row = named_choice_row(state, "gpu", "available-gpus", "GPU", None);
    gpu_row.set_subtitle("Which graphics card renders the game.");

    let presentation_mode_row =
        choice_row::<PresentationMode>(state, "presentation-mode", "Vulkan frame pacing");
    presentation_mode_row.set_subtitle("Immediate gives the lowest delay without V-Sync.");

    let swap_interval_row =
        choice_row::<SwapInterval>(state, "opengl-swap-interval", "OpenGL frame pacing");
    swap_interval_row.set_subtitle("The same choice for the OpenGL renderer.");

    state
        .bind_property("renderer", &gpu_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer != Renderer::OpenGl))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &presentation_mode_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer != Renderer::OpenGl))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &swap_interval_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer != Renderer::Metal))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("Graphics")
        .description("How frames get from Roblox to your screen.")
        .build();
    group.add(&renderer_row);
    group.add(&gpu_row);
    group.add(&presentation_mode_row);
    group.add(&swap_interval_row);
    group.add(&refresh_rate_row(state));
    group.add(&mangohud_row(state));

    group
}

fn renderer_subtitle(vr: bool) -> &'static str {
    if vr {
        "VR needs OpenGL. Turn off Play in VR to change this."
    } else {
        "Automatic uses OpenGL on the built-in AMD graphics that run faster with it, and Metal elsewhere."
    }
}

pub fn input_group(state: &AppState) -> adw::PreferencesGroup {
    let title_bar_row = choice_row::<TitleBar>(state, "title-bar", "Title bar");
    title_bar_row.set_subtitle("Mac-style puts Roblox's menus in the title bar.");

    let menu_bar_row = switch_row(state, "show-menu-bar", "Roblox menus");
    menu_bar_row.set_subtitle("Roblox, Edit and Window. Shortcuts work even without them.");

    let command_key_row = choice_row::<CommandKey>(state, "command-key", "Command key");
    command_key_row.set_subtitle("Acts as ⌘ inside Roblox.");

    let ctrl_for_edit_shortcuts_row =
        switch_row(state, "ctrl-for-edit-shortcuts", "Edit with Ctrl");
    ctrl_for_edit_shortcuts_row
        .set_subtitle("Copy, paste, cut, undo, redo and select all work as on Linux.");

    let plain_ctrl_click_row = switch_row(state, "plain-ctrl-click", "Plain Ctrl+click");
    plain_ctrl_click_row.set_subtitle("Stops Ctrl+click from turning into a right click.");

    state
        .bind_property("command-key", &ctrl_for_edit_shortcuts_row, "sensitive")
        .transform_to(|_, command_key: CommandKey| Some(command_key != CommandKey::Ctrl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("Keyboard, mouse &amp; window")
        .description("How Roblox reacts to your keys, mouse and desktop.")
        .build();
    group.add(&title_bar_row);
    group.add(&menu_bar_row);
    group.add(&command_key_row);
    group.add(&ctrl_for_edit_shortcuts_row);
    group.add(&plain_ctrl_click_row);
    group.add(&web_window_row(state));
    group.add(&web_compositing_row(state));
    if let Some(controller_access_row) = controller_access_row() {
        group.add(&controller_access_row);
    }

    group
}

fn web_window_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "web-window", "Web pages in their own window");
    let is_installed = backend::web_window_is_installed();
    row.set_sensitive(is_installed);
    row.set_subtitle(if is_installed {
        "Helps when pages inside Roblox freeze or stay empty. Needs XylarBlox's Rosemary."
    } else {
        "Not part of this build of XylarBlox."
    });
    row
}

fn web_compositing_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(state, "web-compositing", "Composite web pages");
    row.set_subtitle("Helps when pages inside Roblox flicker or stay empty.");
    row
}

pub fn refresh_rate_row(state: &AppState) -> adw::ActionRow {
    let refresh_rate_input = gtk::Entry::builder()
        .placeholder_text("Automatic")
        .valign(gtk::Align::Center)
        .build();

    let row = adw::ActionRow::builder()
        .title("Refresh rate (Hz)")
        .subtitle("Guest display rate. Automatic follows Player limits above 60 FPS. Studio, VR and lower limits use the monitor.")
        .build();
    row.add_suffix(&refresh_rate_input);

    state
        .bind_property("refresh-rate", &refresh_rate_input, "text")
        .transform_to(|_, rate: u32| Some(refresh_rate_as_text(rate)))
        .transform_from(|_, text: String| refresh_rate_from_text(&text))
        .bidirectional()
        .sync_create()
        .build();

    row
}

fn refresh_rate_as_text(rate: u32) -> String {
    if rate == USE_MONITOR_REFRESH_RATE {
        String::new()
    } else {
        rate.to_string()
    }
}

fn refresh_rate_from_text(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        Some(USE_MONITOR_REFRESH_RATE)
    } else {
        text.parse().ok()
    }
}
