use crate::state::{AppState, FastFlagValue, FastFlags};

#[cfg(target_os = "linux")]
pub use rosemary::{Tuning, fastest_useful_refresh_rate, without_renderer_flags};

#[cfg(test)]
pub const ULTRA_PERFORMANCE_FLAG_COUNT: usize = 11;
const LOWEST_QUALITY_LEVEL: i64 = 1;
const LOWEST_QUALITY_LEVEL_WITH_SHADOWS: i64 = 7;

pub fn ultra_performance_flags() -> FastFlags {
    let mut flags = FastFlags::default();

    flags = flags
        .with(
            "DFFlagTextureQualityOverrideEnabled",
            Some(FastFlagValue::Toggle(true)),
        )
        .with(
            "DFIntTextureQualityOverride",
            Some(FastFlagValue::Number(1)),
        );

    for name in [
        "DFIntCSGLevelOfDetailSwitchingDistance",
        "DFIntCSGLevelOfDetailSwitchingDistanceL12",
        "DFIntCSGLevelOfDetailSwitchingDistanceL23",
        "DFIntCSGLevelOfDetailSwitchingDistanceL34",
    ] {
        flags = flags.with(name, Some(FastFlagValue::Number(0)));
    }

    flags = flags
        .with(
            "DFIntDebugFRMQualityLevelOverride",
            Some(FastFlagValue::Number(LOWEST_QUALITY_LEVEL_WITH_SHADOWS)),
        )
        .with("FIntDebugForceMSAASamples", Some(FastFlagValue::Number(1)))
        .with("FIntFRMMaxGrassDistance", Some(FastFlagValue::Number(0)))
        .with("FIntFRMMinGrassDistance", Some(FastFlagValue::Number(0)))
        .with(
            "FIntGrassMovementReducedMotionFactor",
            Some(FastFlagValue::Number(0)),
        );

    flags
}

pub fn low_end_pc_flags() -> FastFlags {
    ultra_performance_flags()
        .with(
            "DFIntTextureQualityOverride",
            Some(FastFlagValue::Number(0)),
        )
        .with(
            "DFIntDebugFRMQualityLevelOverride",
            Some(FastFlagValue::Number(LOWEST_QUALITY_LEVEL)),
        )
        .with(
            "DFFlagDebugPauseVoxelizer",
            Some(FastFlagValue::Toggle(true)),
        )
}

pub struct GraphicsPreset {
    name: &'static str,
    flags: FastFlags,
}

impl GraphicsPreset {
    pub fn chosen_in(state: &AppState) -> Option<Self> {
        if state.low_end_pc() {
            Some(Self {
                name: "Low-end PC",
                flags: low_end_pc_flags(),
            })
        } else if state.ultra_performance() {
            Some(Self {
                name: "Ultra Performance",
                flags: ultra_performance_flags(),
            })
        } else {
            None
        }
    }

    pub fn applied_to(&self, mut flags: FastFlags) -> FastFlags {
        flags.0.extend(self.flags.0.clone());
        flags
    }

    pub fn log_line(&self) -> String {
        format!(
            "{} preset active: {} aggressive allowlisted FastFlags override conflicting settings",
            self.name,
            self.flags.0.len()
        )
    }
}

#[cfg(target_os = "linux")]
mod rosemary {
    use crate::state::FastFlags;

    const FEWEST_CORES_TO_SPARE: usize = 6;
    const LONG_SPINS: &str = "10000";
    const SHADER_CACHE_GIBIBYTES: u64 = 4;
    const BYTES_IN_A_GIBIBYTE: u64 = 1024 * 1024 * 1024;
    const FASTEST_USEFUL_REFRESH_RATE: u32 = 4000;
    const RENDERER_FLAGS: [&str; 4] = [
        "FFlagDebugGraphicsPreferOpenGL",
        "FFlagDebugGraphicsPreferVulkan",
        "FFlagDebugGraphicsPreferD3D11",
        "FFlagDebugGraphicsDisableMetal",
    ];

    pub struct Tuning {
        pub boost: bool,
        pub usable_cores: usize,
        pub discrete_gpu: bool,
    }

    impl Tuning {
        pub fn spends_more_processor_power(&self) -> bool {
            self.boost && self.discrete_gpu && self.usable_cores >= FEWEST_CORES_TO_SPARE
        }

        pub fn environment(&self) -> Vec<(&'static str, String)> {
            if !self.boost {
                return Vec::new();
            }
            let mut environment = vec![
                (
                    "MESA_SHADER_CACHE_MAX_SIZE",
                    format!("{SHADER_CACHE_GIBIBYTES}G"),
                ),
                (
                    "__GL_SHADER_DISK_CACHE_SIZE",
                    (SHADER_CACHE_GIBIBYTES * BYTES_IN_A_GIBIBYTE).to_string(),
                ),
            ];
            environment.retain(|(name, _): &(&str, String)| std::env::var_os(name).is_none());
            if self.spends_more_processor_power() {
                environment.push(("ROSEMARY_ULOCK_SPINS", LONG_SPINS.to_owned()));
            }
            environment
        }
    }

    pub fn fastest_useful_refresh_rate(rate: u32) -> u32 {
        rate.min(FASTEST_USEFUL_REFRESH_RATE)
    }

    pub fn without_renderer_flags(mut flags: FastFlags) -> (FastFlags, Vec<&'static str>) {
        let removed = RENDERER_FLAGS
            .into_iter()
            .filter(|name| flags.0.remove(*name).is_some())
            .collect();
        (flags, removed)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::state::FastFlagValue;

        fn tuning(boost: bool, usable_cores: usize, discrete_gpu: bool) -> Tuning {
            Tuning {
                boost,
                usable_cores,
                discrete_gpu,
            }
        }

        #[test]
        fn built_in_graphics_keep_the_power_they_share_with_the_processor() {
            assert!(tuning(true, 6, true).spends_more_processor_power());
            assert!(!tuning(true, 16, false).spends_more_processor_power());
            assert!(!tuning(true, 4, true).spends_more_processor_power());
            assert!(!tuning(false, 16, true).spends_more_processor_power());
        }

        #[test]
        fn mesa_reads_its_cache_size_in_gibibytes() {
            let environment = tuning(true, 4, false).environment();
            assert!(environment.contains(&("MESA_SHADER_CACHE_MAX_SIZE", "4G".to_owned())));
            assert!(
                environment.contains(&("__GL_SHADER_DISK_CACHE_SIZE", "4294967296".to_owned()))
            );
        }

        #[test]
        fn long_spins_need_processor_power_to_spare() {
            let spins = |tuning: Tuning| {
                tuning
                    .environment()
                    .iter()
                    .any(|(name, _)| *name == "ROSEMARY_ULOCK_SPINS")
            };
            assert!(spins(tuning(true, 6, true)));
            assert!(!spins(tuning(true, 16, false)));
            assert!(tuning(false, 16, true).environment().is_empty());
        }

        #[test]
        fn only_renderer_flags_are_removed() {
            let flags = FastFlags::default()
                .with(
                    "FFlagDebugGraphicsPreferOpenGL",
                    Some(FastFlagValue::Toggle(true)),
                )
                .with("FFlagDebugSkyGray", Some(FastFlagValue::Toggle(true)));
            let (flags, removed) = without_renderer_flags(flags);
            assert_eq!(removed, ["FFlagDebugGraphicsPreferOpenGL"]);
            assert_eq!(flags.0.len(), 1);
            assert!(flags.get("FFlagDebugSkyGray").is_some());
        }

        #[test]
        fn unlimited_caps_become_a_rate_displays_can_schedule() {
            assert_eq!(fastest_useful_refresh_rate(99_999), 4000);
            assert_eq!(fastest_useful_refresh_rate(165), 165);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_has_every_advertised_flag() {
        let flags = ultra_performance_flags();
        assert_eq!(flags.0.len(), ULTRA_PERFORMANCE_FLAG_COUNT);
        assert_eq!(
            flags.get("DFIntDebugFRMQualityLevelOverride"),
            Some(FastFlagValue::Number(LOWEST_QUALITY_LEVEL_WITH_SHADOWS))
        );
        assert_eq!(
            flags.get("DFFlagTextureQualityOverrideEnabled"),
            Some(FastFlagValue::Toggle(true))
        );
        assert_eq!(
            flags.get("FIntDebugForceMSAASamples"),
            Some(FastFlagValue::Number(1))
        );
    }

    #[test]
    fn preset_keeps_lights_shadows_and_the_sky() {
        let flags = ultra_performance_flags();
        assert!(flags.get("DFFlagDebugPauseVoxelizer").is_none());
        assert!(flags.get("FFlagDebugSkyGray").is_none());
    }

    #[test]
    fn preset_wins_over_conflicting_user_flags() {
        let user = FastFlags::default()
            .with(
                "DFIntTextureQualityOverride",
                Some(FastFlagValue::Number(3)),
            )
            .with("MyOwnFlag", Some(FastFlagValue::Number(7)));

        let state: AppState = gtk::glib::Object::new();
        state.set_ultra_performance(true);
        let merged = GraphicsPreset::chosen_in(&state).unwrap().applied_to(user);

        assert_eq!(
            merged.get("DFIntTextureQualityOverride"),
            Some(FastFlagValue::Number(1))
        );
        assert_eq!(merged.get("MyOwnFlag"), Some(FastFlagValue::Number(7)));
    }

    #[test]
    fn preset_uses_only_allowlisted_names() {
        let allowed = [
            "DFFlagTextureQualityOverrideEnabled",
            "DFIntTextureQualityOverride",
            "DFIntCSGLevelOfDetailSwitchingDistance",
            "DFIntCSGLevelOfDetailSwitchingDistanceL12",
            "DFIntCSGLevelOfDetailSwitchingDistanceL23",
            "DFIntCSGLevelOfDetailSwitchingDistanceL34",
            "DFIntDebugFRMQualityLevelOverride",
            "FIntDebugForceMSAASamples",
            "FIntFRMMaxGrassDistance",
            "FIntFRMMinGrassDistance",
            "FIntGrassMovementReducedMotionFactor",
            "DFFlagDebugPauseVoxelizer",
        ];
        for name in low_end_pc_flags().0.keys() {
            assert!(
                allowed.contains(&name.as_str()),
                "{name} is not allowlisted"
            );
        }
    }

    #[test]
    fn low_end_pc_keeps_the_sky() {
        assert!(low_end_pc_flags().get("FFlagDebugSkyGray").is_none());
    }

    #[test]
    fn low_end_pc_goes_below_ultra_performance() {
        let state: AppState = gtk::glib::Object::new();
        assert!(GraphicsPreset::chosen_in(&state).is_none());

        state.set_ultra_performance(true);
        state.set_low_end_pc(true);
        let flags = GraphicsPreset::chosen_in(&state)
            .unwrap()
            .applied_to(FastFlags::default());

        assert_eq!(
            flags.get("DFIntDebugFRMQualityLevelOverride"),
            Some(FastFlagValue::Number(LOWEST_QUALITY_LEVEL))
        );
        assert_eq!(
            flags.get("DFIntTextureQualityOverride"),
            Some(FastFlagValue::Number(0))
        );
    }
}
