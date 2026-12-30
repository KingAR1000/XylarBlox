use super::bound_rows::{choice_row, named_choice_row, number_row, switch_row};
use crate::backend;
use crate::localization::{tr, tr_format, translatable};
use crate::state::{
    AndroidBackground, AndroidFramePacing, AndroidGraphics, AndroidSoundDelay, AndroidTitleBar,
    AppState,
};
use adw::prelude::*;
use gtk::glib;
use std::ops::RangeInclusive;

const RENDER_SCALES: RangeInclusive<u32> = 50..=200;
const RENDER_SCALE_STEP: u32 = 25;
const CANCEL_RESPONSE: &str = "cancel";
const REMOVE_RESPONSE: &str = "remove";
const WHAT_IT_IS: &str = translatable(
    "Runs Roblox's Android app with XylarBlox {version}, a community project. Roblox doesn't support it, so your account could be at risk. You sign in separately from Rosemary.",
);

pub fn android_runtime_group(state: &AppState) -> adw::PreferencesGroup {
    let install_button = gtk::Button::builder().valign(gtk::Align::Center).build();
    install_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| {
            let is_complete =
                !state.android_engine_version().is_empty() && state.roblox_installed();
            if is_complete && !state.android_update_ready() {
                backend::check_for_android_update(&state);
            } else {
                backend::install_android(&state);
            }
        }
    ));
    let remove_button = gtk::Button::builder()
        .label(tr("Remove"))
        .valign(gtk::Align::Center)
        .build();
    remove_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| confirm_removal(button, &state)
    ));

    let row = adw::ActionRow::builder()
        .title(tr("Installed version"))
        .build();
    row.add_suffix(&install_button);
    row.add_suffix(&remove_button);
    state.follow_properties(
        &[
            "roblox-version",
            "android-engine-version",
            "android-update-status",
            "android-update-ready",
            "busy",
            "running",
        ],
        glib::clone!(
            #[weak]
            row,
            #[weak]
            install_button,
            #[weak]
            remove_button,
            move |state| {
                let engine = state.android_engine_version();
                let is_complete = !engine.is_empty() && state.roblox_installed();
                let status = state.android_update_status();
                let is_only_a_check = is_complete && !state.android_update_ready();
                row.set_subtitle(&if is_complete && !status.is_empty() {
                    format!("Roblox {}\n{status}", state.roblox_version())
                } else if is_complete {
                    tr_format!(
                        "Roblox {roblox}. Updates arrive when you play.",
                        roblox = state.roblox_version()
                    )
                } else {
                    tr("Not on this computer yet").to_owned()
                });
                if is_only_a_check {
                    install_button.remove_css_class("suggested-action");
                } else {
                    install_button.add_css_class("suggested-action");
                }
                install_button.set_label(if is_only_a_check {
                    tr("Look for updates")
                } else if is_complete {
                    tr("Update")
                } else {
                    tr("Install")
                });
                let is_idle = !state.busy() && !state.running();
                install_button.set_sensitive(is_idle);
                remove_button.set_sensitive(is_idle);
                remove_button.set_visible(!engine.is_empty() || state.roblox_installed());
            }
        ),
    );

    let group = adw::PreferencesGroup::builder()
        .title("Android")
        .description(tr(WHAT_IT_IS).replace("{version}", env!("CARGO_PKG_VERSION")))
        .build();
    group.add(&row);
    group
}

fn confirm_removal(button: &gtk::Button, state: &AppState) {
    let dialog = adw::AlertDialog::builder()
        .heading(tr("Remove the Android runtime?"))
        .body(tr(
            "Your sign-in and Roblox settings stay. You can install it again whenever you like.",
        ))
        .build();
    dialog.add_response(CANCEL_RESPONSE, tr("Cancel"));
    dialog.add_response(REMOVE_RESPONSE, tr("Remove"));
    dialog.set_response_appearance(REMOVE_RESPONSE, adw::ResponseAppearance::Destructive);
    dialog.set_close_response(CANCEL_RESPONSE);
    dialog.connect_response(
        Some(REMOVE_RESPONSE),
        glib::clone!(
            #[strong]
            state,
            move |_, _| backend::remove_android(&state)
        ),
    );
    dialog.present(Some(button));
}

pub fn android_graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let graphics_row = choice_row::<AndroidGraphics>(state, "android-graphics", tr("Renderer"));
    graphics_row.set_subtitle(tr(
        "Automatic uses Vulkan and falls back to OpenGL ES when it isn't available.",
    ));

    let gpu_row = named_choice_row(state, "gpu", "available-gpus", "GPU", None);
    gpu_row.set_subtitle(tr("Which graphics card renders the game."));

    let pacing_row =
        choice_row::<AndroidFramePacing>(state, "android-frame-pacing", tr("Frame pacing"));
    pacing_row.set_subtitle(tr("Immediate gives the lowest delay without V-Sync."));
    state
        .bind_property("android-graphics", &pacing_row, "sensitive")
        .transform_to(|_, graphics: AndroidGraphics| Some(graphics != AndroidGraphics::OpenGlEs))
        .sync_create()
        .build();

    let scale_row = number_row(
        state,
        "android-render-scale",
        tr("Render scale (%)"),
        RENDER_SCALES,
        RENDER_SCALE_STEP,
    );
    scale_row.set_subtitle(tr(
        "Below 100 the game is less sharp but lighter on the graphics card.",
    ));

    let smoothing_row = switch_row(state, "android-edge-smoothing", tr("Smooth edges"));
    smoothing_row.set_subtitle(tr(
        "Turn it off for more FPS with Vulkan. Edges look more jagged.",
    ));
    state
        .bind_property("android-graphics", &smoothing_row, "sensitive")
        .transform_to(|_, graphics: AndroidGraphics| Some(graphics != AndroidGraphics::OpenGlEs))
        .sync_create()
        .build();

    let lighter_row = switch_row(state, "android-lighter-graphics", tr("Lighter graphics"));
    lighter_row.set_subtitle(tr(
        "Stops Roblox from raising its graphics by itself. More FPS, less detail.",
    ));

    let delay_row = switch_row(state, "android-low-delay", tr("Lower input delay"));
    delay_row.set_subtitle(tr(
        "With Vulkan, the mouse and keys answer sooner. Costs some FPS.",
    ));
    state
        .bind_property("android-graphics", &delay_row, "sensitive")
        .transform_to(|_, graphics: AndroidGraphics| Some(graphics != AndroidGraphics::OpenGlEs))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr("Graphics"))
        .description(tr("How frames get from Roblox to your screen."))
        .build();
    group.add(&graphics_row);
    group.add(&gpu_row);
    group.add(&pacing_row);
    let even_frames = switch_row(
        state,
        "android-even-frames",
        tr("Even frame timing at 60 FPS"),
    );
    even_frames.set_subtitle(tr("With Vulkan and automatic frame pacing, holds early frames for up to 4 ms. This can add input delay."));
    state.follow_properties(
        &["android-graphics", "android-frame-pacing"],
        glib::clone!(
            #[weak]
            even_frames,
            move |state| even_frames.set_sensitive(state.supports_even_frames())
        ),
    );
    group.add(&even_frames);
    group.add(&smoothing_row);
    group.add(&lighter_row);
    let sharp = switch_row(
        state,
        "android-sharp-textures",
        tr("High-resolution textures"),
    );
    sharp.set_subtitle(tr(
        "Requests sharper textures for details like crosshairs. Uses more graphics memory.",
    ));
    group.add(&sharp);
    group.add(&delay_row);
    group.add(&scale_row);
    if backend::mangohud_is_installed() {
        let hud = switch_row(state, "android-mangohud", "MangoHud");
        hud.set_subtitle(tr(
            "Shows FPS and frame times inside the Roblox window. It can cost some FPS.",
        ));
        group.add(&hud);
    }
    group
}

pub fn android_window_group(state: &AppState) -> adw::PreferencesGroup {
    let title_bar_row = choice_row::<AndroidTitleBar>(state, "android-title-bar", tr("Title bar"));

    let background_row = choice_row::<AndroidBackground>(
        state,
        "android-background",
        tr("Slow Roblox down in the background"),
    );
    background_row.set_subtitle(tr("Saves power while you aren't looking at the game."));

    let sound_row =
        choice_row::<AndroidSoundDelay>(state, "android-sound-delay", tr("Sound delay"));
    sound_row.set_subtitle(tr("Go back to Normal if the sound crackles."));

    let gamepad_row = switch_row(state, "android-gamepad", tr("Controllers"));

    let group = adw::PreferencesGroup::builder()
        .title(tr("Window, sound &amp; controllers"))
        .build();
    group.add(&title_bar_row);
    group.add(&background_row);
    group.add(&sound_row);
    group.add(&gamepad_row);
    group
}

pub fn android_privacy_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Android").build();
    state.follow_properties(
        &backend::PRIVACY_PROPERTIES_ANDROID_IGNORES,
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_description(Some(&what_android_ignores(state)))
        ),
    );
    group
}

fn what_android_ignores(state: &AppState) -> String {
    let ignored = backend::privacy_options_android_ignores(state);
    if ignored.is_empty() {
        tr("Hiding files, blocking the microphone, telemetry and voice chat only work with Rosemary.")
            .to_owned()
    } else {
        tr_format!(
            "You turned these on for Rosemary, and Android can't keep them: {options}",
            options = ignored.join(", ")
        )
    }
}
