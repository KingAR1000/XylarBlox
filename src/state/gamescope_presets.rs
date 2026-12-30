use super::{AppState, Choice, GamescopeWindow, Upscaler};
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GamescopeValues {
    pub window: GamescopeWindow,
    #[serde(skip_serializing_if = "super::gamescope::motion_blur_off")]
    pub motion_blur: u32,
    pub upscaling: bool,
    pub upscaler: Upscaler,
    pub sharpness: u32,
    pub game_width: u32,
    pub game_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub limits_fps: bool,
    pub fps_limit: u32,
    pub unfocused_fps_limit: u32,
    pub frees_mouse: bool,
    pub adaptive_sync: bool,
    pub extra_options: String,
}

impl GamescopeValues {
    pub const PROPERTIES: [&str; 15] = [
        "gamescope-window",
        "gamescope-motion-blur",
        "gamescope-upscaling",
        "gamescope-upscaler",
        "gamescope-sharpness",
        "gamescope-game-width",
        "gamescope-game-height",
        "gamescope-output-width",
        "gamescope-output-height",
        "gamescope-limits-fps",
        "gamescope-fps-limit",
        "gamescope-unfocused-fps-limit",
        "gamescope-frees-mouse",
        "gamescope-adaptive-sync",
        "gamescope-extra-options",
    ];

    pub fn of(state: &AppState) -> Self {
        Self {
            window: state.gamescope_window(),
            motion_blur: state.gamescope_motion_blur(),
            upscaling: state.gamescope_upscaling(),
            upscaler: state.gamescope_upscaler(),
            sharpness: state.gamescope_sharpness(),
            game_width: state.gamescope_game_width(),
            game_height: state.gamescope_game_height(),
            output_width: state.gamescope_output_width(),
            output_height: state.gamescope_output_height(),
            limits_fps: state.gamescope_limits_fps(),
            fps_limit: state.gamescope_fps_limit(),
            unfocused_fps_limit: state.gamescope_unfocused_fps_limit(),
            frees_mouse: state.gamescope_frees_mouse(),
            adaptive_sync: state.gamescope_adaptive_sync(),
            extra_options: state.gamescope_extra_options(),
        }
    }

    pub fn apply_to(&self, state: &AppState) {
        state.set_gamescope_window(self.window);
        state.set_gamescope_motion_blur(self.motion_blur.min(super::MAX_MOTION_BLUR));
        state.set_gamescope_upscaling(self.upscaling);
        state.set_gamescope_upscaler(self.upscaler);
        state.set_gamescope_sharpness(self.sharpness);
        state.set_gamescope_game_width(self.game_width);
        state.set_gamescope_game_height(self.game_height);
        state.set_gamescope_output_width(self.output_width);
        state.set_gamescope_output_height(self.output_height);
        state.set_gamescope_limits_fps(self.limits_fps);
        state.set_gamescope_fps_limit(self.fps_limit);
        state.set_gamescope_unfocused_fps_limit(self.unfocused_fps_limit);
        state.set_gamescope_frees_mouse(self.frees_mouse);
        state.set_gamescope_adaptive_sync(self.adaptive_sync);
        state.set_gamescope_extra_options(self.extra_options.as_str());
    }

    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.upscaling {
            parts.push(match (self.game_width, self.game_height) {
                (0, 0) => tr("Screen size").to_owned(),
                (width, height) => format!("{width} × {height}"),
            });
            parts.push(self.upscaler.label().to_owned());
        } else {
            parts.push(tr("No upscaling").to_owned());
        }
        if self.limits_fps && self.fps_limit > 0 {
            parts.push(format!("{} FPS", self.fps_limit));
        }
        if self.motion_blur > 0 {
            parts.push(format!(
                "{} {}%",
                tr("Motion blur"),
                self.motion_blur.min(super::MAX_MOTION_BLUR)
            ));
        }
        parts.push(self.window.label().to_owned());
        parts.join(" · ")
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamescopePreset {
    pub name: String,
    pub values: GamescopeValues,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed, Serialize, Deserialize)]
#[boxed_type(name = "XylarBloxGamescopePresets")]
#[serde(transparent)]
pub struct GamescopePresets(pub Vec<GamescopePreset>);

impl GamescopePresets {
    pub fn save(&mut self, name: &str, values: GamescopeValues) {
        match self.0.iter_mut().find(|preset| preset.name == name) {
            Some(preset) => preset.values = values,
            None => self.0.push(GamescopePreset {
                name: name.to_owned(),
                values,
            }),
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.0.retain(|preset| preset.name != name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preset_brings_back_every_value() {
        let state: AppState = glib::Object::new();
        let chosen = GamescopeValues {
            window: GamescopeWindow::Borderless,
            motion_blur: 75,
            upscaling: true,
            upscaler: Upscaler::Nis,
            sharpness: 7,
            game_width: 960,
            game_height: 540,
            output_width: 1920,
            output_height: 1080,
            limits_fps: true,
            fps_limit: 90,
            unfocused_fps_limit: 30,
            frees_mouse: true,
            adaptive_sync: true,
            extra_options: "-e".to_owned(),
        };
        chosen.apply_to(&state);
        assert_eq!(GamescopeValues::of(&state), chosen);
        assert_eq!(
            chosen.summary(),
            "960 × 540 · NVIDIA NIS · 90 FPS · Motion blur 75% · Borderless"
        );
    }

    #[test]
    fn old_presets_have_no_blur_and_keep_the_same_backup_fields() {
        let old: GamescopeValues = toml::from_str("upscaling = true").unwrap();
        assert_eq!(old.motion_blur, 0);
        assert!(!toml::to_string(&old).unwrap().contains("motion_blur"));
        let state: AppState = glib::Object::new();
        state.set_gamescope_motion_blur(75);
        old.apply_to(&state);
        assert_eq!(state.gamescope_motion_blur(), 0);
    }

    #[test]
    fn saving_under_the_same_name_replaces_the_preset() {
        let mut presets = GamescopePresets::default();
        presets.save("Fast", GamescopeValues::default());
        presets.save("Sharp", GamescopeValues::default());
        let faster = GamescopeValues {
            game_width: 960,
            ..Default::default()
        };
        presets.save("Fast", faster.clone());
        assert_eq!(presets.0.len(), 2);
        assert_eq!(presets.0[0].values, faster);
        presets.remove("Fast");
        assert_eq!(presets.0.len(), 1);
        assert_eq!(presets.0[0].name, "Sharp");
    }

    #[test]
    fn presets_survive_the_settings_file() {
        #[derive(Serialize, Deserialize)]
        struct File {
            presets: GamescopePresets,
        }
        let mut presets = GamescopePresets::default();
        presets.save("Fast \"one\"", GamescopeValues::default());
        let text = toml::to_string(&File {
            presets: presets.clone(),
        })
        .unwrap();
        assert_eq!(toml::from_str::<File>(&text).unwrap().presets, presets);
    }
}
