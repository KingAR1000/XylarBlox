use crate::state::{FastFlagValue, FastFlags};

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

const TEXTURE_LEVEL_IS_CHOSEN_FLAG: &str = "DFFlagTextureQualityOverrideEnabled";
const TEXTURE_LEVEL_FLAG: &str = "DFIntTextureQualityOverride";
const SHARPEST_TEXTURE_LEVEL: i64 = 3;
const LIGHTER_TEXTURE_LEVEL: i64 = 2;
const LEAST_MEMORY_FOR_THE_SHARPEST_TEXTURES_MIB: u64 = 7 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoostEffect {
    SeparateCardAndProcessor,
    SeparateCard,
    ShaderCacheOnly,
}

pub struct Tuning {
    pub boost: bool,
    pub usable_cores: usize,
    pub discrete_gpu: bool,
}

impl Tuning {
    pub fn spends_more_processor_power(&self) -> bool {
        self.boost && self.discrete_gpu && self.usable_cores >= FEWEST_CORES_TO_SPARE
    }

    pub fn boost_effect(&self) -> BoostEffect {
        match (self.discrete_gpu, self.usable_cores) {
            (false, _) => BoostEffect::ShaderCacheOnly,
            (true, cores) if cores >= FEWEST_CORES_TO_SPARE => {
                BoostEffect::SeparateCardAndProcessor
            }
            (true, _) => BoostEffect::SeparateCard,
        }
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

pub fn with_textures_opengl_would_blur(flags: FastFlags, total_memory_mib: u64) -> FastFlags {
    let level = if total_memory_mib >= LEAST_MEMORY_FOR_THE_SHARPEST_TEXTURES_MIB {
        SHARPEST_TEXTURE_LEVEL
    } else {
        LIGHTER_TEXTURE_LEVEL
    };
    with_texture_level(flags, level)
}

pub fn with_android_textures(flags: FastFlags, enabled: bool) -> FastFlags {
    if enabled {
        with_texture_level(flags, SHARPEST_TEXTURE_LEVEL)
    } else {
        flags
    }
}

fn with_texture_level(flags: FastFlags, level: i64) -> FastFlags {
    let is_already_chosen = [TEXTURE_LEVEL_IS_CHOSEN_FLAG, TEXTURE_LEVEL_FLAG]
        .iter()
        .any(|name| flags.0.contains_key(*name));
    if is_already_chosen {
        return flags;
    }
    flags
        .with(
            TEXTURE_LEVEL_IS_CHOSEN_FLAG,
            Some(FastFlagValue::Toggle(true)),
        )
        .with(TEXTURE_LEVEL_FLAG, Some(FastFlagValue::Number(level)))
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
    fn the_boost_only_promises_what_it_does_here() {
        assert_eq!(
            tuning(true, 16, false).boost_effect(),
            BoostEffect::ShaderCacheOnly
        );
        for cores in [4, 6] {
            assert_eq!(
                tuning(true, cores, true).boost_effect() == BoostEffect::SeparateCardAndProcessor,
                tuning(true, cores, true).spends_more_processor_power()
            );
        }
    }

    #[test]
    fn mesa_reads_its_cache_size_in_gibibytes() {
        let environment = tuning(true, 4, false).environment();
        assert!(environment.contains(&("MESA_SHADER_CACHE_MAX_SIZE", "4G".to_owned())));
        assert!(environment.contains(&("__GL_SHADER_DISK_CACHE_SIZE", "4294967296".to_owned())));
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
    fn opengl_gets_sharp_textures_unless_the_player_chose_a_level() {
        let level = |flags: &FastFlags| flags.0.get(TEXTURE_LEVEL_FLAG).cloned();
        let sharpest = with_textures_opengl_would_blur(FastFlags::default(), 16_000);
        assert_eq!(level(&sharpest), Some(FastFlagValue::Number(3)));
        let lighter = with_textures_opengl_would_blur(FastFlags::default(), 4_000);
        assert_eq!(level(&lighter), Some(FastFlagValue::Number(2)));
        let chosen = FastFlags::default().with(TEXTURE_LEVEL_FLAG, Some(FastFlagValue::Number(0)));
        assert_eq!(
            with_textures_opengl_would_blur(chosen.clone(), 16_000),
            chosen
        );
    }

    #[test]
    fn unlimited_caps_become_a_rate_displays_can_schedule() {
        assert_eq!(fastest_useful_refresh_rate(99_999), 4000);
        assert_eq!(fastest_useful_refresh_rate(165), 165);
    }
}
