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
        title: "Geometry",
        flags: &[
            number(
                "DFIntCSGLevelOfDetailSwitchingDistance",
                "Model detail distance",
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL12",
                "Model detail distance, level 1 to 2",
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL23",
                "Model detail distance, level 2 to 3",
            ),
            number(
                "DFIntCSGLevelOfDetailSwitchingDistanceL34",
                "Model detail distance, level 3 to 4",
            ),
        ],
    },
    FlagCategory {
        title: "Rendering",
        flags: &[
            toggle(
                "FFlagHandleAltEnterFullscreenManually",
                "Let Roblox handle Alt+Enter",
            ),
            toggle(
                "DFFlagTextureQualityOverrideEnabled",
                "Use the texture quality below",
            ),
            number("DFIntTextureQualityOverride", "Texture level"),
            number("FIntDebugForceMSAASamples", "MSAA samples"),
            toggle("DFFlagDisableDPIScale", "Ignore DPI scaling"),
            toggle("FFlagDebugSkyGray", "Plain gray sky"),
            toggle("DFFlagDebugPauseVoxelizer", "Freeze voxel lighting"),
            number("DFIntDebugFRMQualityLevelOverride", "Fixed graphics level"),
            number("FIntFRMMaxGrassDistance", "Grass distance, maximum"),
            number("FIntFRMMinGrassDistance", "Grass distance, minimum"),
        ],
    },
    FlagCategory {
        title: "User interface",
        flags: &[number(
            "FIntGrassMovementReducedMotionFactor",
            "Grass sway with reduced motion",
        )],
    },
];

pub fn is_listed(name: &str) -> bool {
    ALLOWLIST
        .iter()
        .flat_map(|category| category.flags)
        .any(|flag| flag.name == name)
}
