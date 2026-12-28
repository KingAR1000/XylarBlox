use crate::localization::translatable;

#[derive(Clone, Copy)]
pub enum FlagKind {
    Toggle,
    Number,
}

pub struct AllowlistedFlag {
    pub name: &'static str,
    pub title: &'static str,
    pub kind: FlagKind,
}

pub struct FlagCategory {
    pub title: &'static str,
    pub flags: &'static [AllowlistedFlag],
}

const fn toggle(name: &'static str, title: &'static str) -> AllowlistedFlag {
    AllowlistedFlag {
        name,
        title,
        kind: FlagKind::Toggle,
    }
}

const fn number(name: &'static str, title: &'static str) -> AllowlistedFlag {
    AllowlistedFlag {
        name,
        title,
        kind: FlagKind::Number,
    }
}

pub const ALLOWLIST_SOURCE: &str =
    "https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569";

pub const ALLOWLIST: &[FlagCategory] = &[
    FlagCategory {
        title: translatable("Geometry"),
        flags: &[
            number(
                "DFIntCSGLevelOfDetailSwitchingDistance",
                translatable("Model detail distance"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL12",
                translatable("Model detail distance, level 1 to 2"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL23",
                translatable("Model detail distance, level 2 to 3"),
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL34",
                translatable("Model detail distance, level 3 to 4"),
            ),
        ],
    },
    FlagCategory {
        title: translatable("Rendering"),
        flags: &[
            toggle(
                "FFlagHandleAltEnterFullscreenManually",
                translatable("Let Roblox handle Alt+Enter"),
            ),
            toggle(
                "DFFlagTextureQualityOverrideEnabled",
                translatable("Use the texture quality below"),
            ),
            number("DFIntTextureQualityOverride", translatable("Texture level")),
            number("FIntDebugForceMSAASamples", translatable("MSAA samples")),
            toggle("DFFlagDisableDPIScale", translatable("Ignore DPI scaling")),
            toggle("FFlagDebugSkyGray", translatable("Plain gray sky")),
            toggle(
                "DFFlagDebugPauseVoxelizer",
                translatable("Freeze voxel lighting"),
            ),
            number(
                "DFIntDebugFRMQualityLevelOverride",
                translatable("Fixed graphics level"),
            ),
            number(
                "FIntFRMMaxGrassDistance",
                translatable("Grass distance, maximum"),
            ),
            number(
                "FIntFRMMinGrassDistance",
                translatable("Grass distance, minimum"),
            ),
        ],
    },
    FlagCategory {
        title: translatable("User interface"),
        flags: &[number(
            "FIntGrassMovementReducedMotionFactor",
            translatable("Grass sway with reduced motion"),
        )],
    },
];

pub fn is_listed(name: &str) -> bool {
    ALLOWLIST
        .iter()
        .flat_map(|category| category.flags)
        .any(|flag| flag.name == name)
}
