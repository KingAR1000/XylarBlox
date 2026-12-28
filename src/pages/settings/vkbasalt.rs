use super::bound_rows::{number_row, switch_row};
use crate::backend;
use crate::localization::{tr, tr_format, translatable};
use crate::state::{AppState, Client, Renderer};
use crate::utils::{is_running_in_flatpak, path_for_display};
use adw::prelude::*;
use gtk::glib;

const FLATPAK_INSTALL_COMMAND: &str =
    "flatpak install flathub org.freedesktop.Platform.VulkanLayer.vkBasalt";
const HIGHEST_SHARPNESS: u32 = 100;
const SHARPNESS_STEP: u32 = 5;
const WHAT_IT_DOES: &str = translatable(
    "Sharpens and smooths the finished picture. It costs a few FPS. Scroll Lock turns it on and off while you play.",
);

pub fn vkbasalt_group(state: &AppState) -> adw::PreferencesGroup {
    let enable = switch_row(state, "vkbasalt", tr("Use vkBasalt"));
    let sharpness = number_row(
        state,
        "vkbasalt-sharpness",
        tr("Sharpness (%)"),
        0..=HIGHEST_SHARPNESS,
        SHARPNESS_STEP,
    );
    let antialiasing = switch_row(state, "vkbasalt-antialiasing", tr("Smooth jagged edges"));
    antialiasing.set_subtitle(tr("SMAA, before the sharpening"));

    let own_configuration = backend::vkbasalt_configuration_file();
    let group = adw::PreferencesGroup::builder()
        .title(tr("Shaders"))
        .description(tr(WHAT_IT_DOES))
        .build();
    group.add(&enable);
    if own_configuration.is_file() {
        enable.set_tooltip_text(Some(&tr_format!(
            "Using your own effects from {file}",
            file = path_for_display(&own_configuration)
        )));
    } else {
        group.add(&sharpness);
        group.add(&antialiasing);
    }

    state.follow_properties(
        &["renderer", "available-gpus", "vr", "vkbasalt"],
        glib::clone!(
            #[weak]
            enable,
            #[weak]
            sharpness,
            #[weak]
            antialiasing,
            move |state| {
                let problem = problem(state);
                enable.set_subtitle(problem.unwrap_or(tr("Works with the Metal renderer")));
                enable.set_sensitive(problem.is_none() || state.vkbasalt());
                for row in [
                    sharpness.upcast_ref::<gtk::Widget>(),
                    antialiasing.upcast_ref(),
                ] {
                    row.set_sensitive(problem.is_none() && state.vkbasalt());
                }
            }
        ),
    );
    group
}

fn problem(state: &AppState) -> Option<&'static str> {
    if !backend::vkbasalt_is_installed() {
        Some(if is_running_in_flatpak() {
            FLATPAK_INSTALL_COMMAND
        } else {
            tr("Install vkBasalt with your package manager first")
        })
    } else if state.vr() || backend::renderer_for(state, Client::Player) == Renderer::OpenGl {
        Some(tr("Needs the Metal renderer, chosen under Graphics"))
    } else {
        None
    }
}
