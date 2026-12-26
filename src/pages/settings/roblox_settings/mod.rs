mod choices;
mod frame_rate;
mod rows;

use crate::backend;
use crate::state::{AppState, RobloxSetting, RobloxSettings};
use adw::prelude::*;
use choices::{
    CAMERA_MOVEMENT_MODES, CONTROL_MODES, CUSTOM_CAMERA_MODES, MOVEMENT_MODES, OPTIMIZATION_MODES,
    PEOPLE_PAGE_LAYOUTS, SAVED_QUALITY_LEVELS, TEXT_SIZES, VR_COMFORT_PRESETS,
};
use frame_rate::frame_rate_rows;
use gtk::glib;
use rows::{Choices, NumberRange, ShownAs, choice_row, number_row, toggle_row};

const PROPERTIES_THAT_DECIDE_STATUS: [&str; 2] = ["roblox-settings", "running"];

const ENGINE_QUALITY: NumberRange = NumberRange {
    lowest: 0.0,
    highest: 21.0,
    step: 1.0,
    digits: 0,
    shown_as: ShownAs::Integer,
};
const FRACTION_VOLUME: NumberRange = NumberRange {
    lowest: 0.0,
    highest: 100.0,
    step: 10.0,
    digits: 0,
    shown_as: ShownAs::Percentage,
};
const VOICE_CHAT_VOLUME: NumberRange = NumberRange {
    highest: 200.0,
    ..FRACTION_VOLUME
};
const MOUSE_SENSITIVITY: NumberRange = NumberRange {
    lowest: 0.01,
    highest: 4.0,
    step: 0.05,
    digits: 2,
    shown_as: ShownAs::Decimal,
};
const GAMEPAD_SENSITIVITY: NumberRange = NumberRange {
    highest: 10.0,
    ..MOUSE_SENSITIVITY
};

pub fn roblox_settings_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&status_group(state));
    for group in [
        graphics_group(state),
        audio_group(state),
        camera_group(state),
        controller_group(state),
        interface_group(state),
        accessibility_group(state),
        vr_group(state),
        profiler_group(state),
    ] {
        show_only_when_found(&group, state);
        section.append(&group);
    }
    section.connect_map(glib::clone!(
        #[strong]
        state,
        move |_| backend::reload_roblox_settings(&state)
    ));

    section
}

fn status_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("In-game settings");
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_STATUS,
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_description(Some(&status_description(state)))
        ),
    );
    group
}

fn status_description(state: &AppState) -> String {
    match state.roblox_settings() {
        RobloxSettings::NotCreated => {
            "Nothing to show until you've played once."
                .to_owned()
        }
        RobloxSettings::Unreadable(reason) => {
            let reason = glib::markup_escape_text(&reason);
            format!("Roblox's settings file is unreadable: {reason}")
        }
        RobloxSettings::Found(_) if state.running() => {
            "Locked while Roblox is open, because it would undo your changes."
                .to_owned()
        }
        RobloxSettings::Found(_) => "The same options as Roblox's own menu, read from GlobalBasicSettings. Not all of them work on every setup."
            .to_owned(),
    }
}

fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Picture");
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(state);
    group.add(&frame_rate_row);
    group.add(&custom_frame_rate_row);
    group.add(&token_row(
        state,
        "SavedQualityLevel",
        "Graphics level",
        "Used from the next launch",
        SAVED_QUALITY_LEVELS,
    ));
    group.add(&token_row(
        state,
        "GraphicsOptimizationMode",
        "Manual level",
        "Ignored when the graphics level is automatic",
        OPTIMIZATION_MODES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::integer("GraphicsQualityLevel"),
        "Level in use",
        "Counted on a different scale from the graphics level",
        ENGINE_QUALITY,
    ));
    group.add(&toggle(state, "Fullscreen", "Fullscreen"));
    group.add(&toggle(
        state,
        "PerformanceStatsVisible",
        "Performance stats",
    ));
    group
}

fn audio_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Audio");
    for (name, title, range) in [
        ("MasterVolume", "Master volume (%)", FRACTION_VOLUME),
        ("VoiceChatVolume", "Voice volume (%)", VOICE_CHAT_VOLUME),
        ("PartyVoiceVolume", "Party volume (%)", FRACTION_VOLUME),
    ] {
        let setting = RobloxSetting::decimal(name);
        group.add(&number_row(state, setting, title, "", range));
    }
    group
}

fn camera_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Controls");
    group.add(&token_row(
        state,
        "ComputerCameraMovementMode",
        "Camera mode",
        "",
        CAMERA_MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "CameraMode",
        "Extra camera mode",
        "Roblox saves this apart from the camera mode",
        CUSTOM_CAMERA_MODES,
    ));
    group.add(&token_row(
        state,
        "ComputerMovementMode",
        "Movement",
        "",
        MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "ControlMode",
        "Mouse lock",
        "Mouse lock switch adds a key that locks the pointer",
        CONTROL_MODES,
    ));
    group.add(&toggle(state, "CameraYInverted", "Flip camera up and down"));
    for (setting, title) in [
        (RobloxSetting::decimal("MouseSensitivity"), "Camera speed"),
        (
            RobloxSetting::vector_x("MouseSensitivityFirstPerson"),
            "First person, horizontal",
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            "First person, vertical",
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityThirdPerson"),
            "Third person, horizontal",
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityThirdPerson"),
            "Third person, vertical",
        ),
    ] {
        group.add(&number_row(state, setting, title, "", MOUSE_SENSITIVITY));
    }
    group
}

fn controller_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Gamepad");
    group.add(&number_row(
        state,
        RobloxSetting::decimal("GamepadCameraSensitivity"),
        "Gamepad camera speed",
        "",
        GAMEPAD_SENSITIVITY,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("HapticStrength"),
        "Rumble (%)",
        "",
        FRACTION_VOLUME,
    ));
    group
}

fn interface_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Screen and chat");
    for (name, title) in [
        ("ChatVisible", "Chat"),
        ("PlayerListVisible", "Player list"),
        ("PlayerNamesEnabled", "Player names"),
        ("BadgeVisible", "Badge pop-ups"),
    ] {
        group.add(&toggle(state, name, title));
    }
    group.add(&token_row(
        state,
        "PeoplePageLayout",
        "People page layout",
        "",
        PEOPLE_PAGE_LAYOUTS,
    ));
    for (name, title) in [
        ("ChatTranslationEnabled", "Translate chat"),
        ("ChatTranslationToggleEnabled", "Translate button in chat"),
        ("UiNavigationKeyBindEnabled", "UI navigation key"),
        ("AllTutorialsDisabled", "Skip tutorials"),
    ] {
        group.add(&toggle(state, name, title));
    }
    group
}

fn accessibility_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Accessibility");
    group.add(&token_row(
        state,
        "PreferredTextSize",
        "Font size",
        "",
        TEXT_SIZES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("PreferredTransparency"),
        "See-through panels (%)",
        "0 is fully solid, 100 is Roblox's default",
        FRACTION_VOLUME,
    ));
    group.add(&toggle(state, "ReducedMotion", "Less motion"));
    group.add(&toggle(state, "ReadAloud", "Screen reader"));
    group
}

fn vr_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("VR comfort");
    group.add(&token_row(
        state,
        "VRComfortSetting",
        "Comfort level",
        "Pick Custom to tune each option yourself",
        VR_COMFORT_PRESETS,
    ));
    for (name, title) in [
        ("VignetteEnabled", "Vignette"),
        ("VRSmoothRotationEnabled", "Smooth rotation"),
        (
            "VRThirdPersonFollowCamEnabled",
            "Third person follow camera",
        ),
        ("VignetteEnabledCustomOption", "Custom preset: vignette"),
        (
            "VRSmoothRotationEnabledCustomOption",
            "Custom preset: smooth rotation",
        ),
        (
            "VRThirdPersonFollowCamEnabledCustomOption",
            "Custom preset: third person follow camera",
        ),
    ] {
        group.add(&toggle(state, name, title));
    }
    group
}

fn profiler_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("MicroProfiler");
    group.add(&toggle(
        state,
        "OnScreenProfilerEnabled",
        "Profiler overlay",
    ));
    group.add(&toggle(
        state,
        "MicroProfilerWebServerEnabled",
        "Profiler in the browser",
    ));
    group
}

fn toggle(state: &AppState, name: &'static str, title: &str) -> adw::SwitchRow {
    toggle_row(state, RobloxSetting::toggle(name), title, "")
}

fn token_row(
    state: &AppState,
    name: &'static str,
    title: &str,
    subtitle: &str,
    choices: Choices,
) -> adw::ComboRow {
    choice_row(state, RobloxSetting::token(name), title, subtitle, choices)
}

fn group(title: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder().title(title).build()
}

fn show_only_when_found(group: &adw::PreferencesGroup, state: &AppState) {
    state
        .bind_property("roblox-settings", group, "visible")
        .transform_to(|_, settings: RobloxSettings| {
            Some(matches!(settings, RobloxSettings::Found(_)))
        })
        .sync_create()
        .build();
}
