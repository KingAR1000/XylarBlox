use super::rows::Choices;
use crate::localization::translatable;

pub const FRAME_RATES: Choices = &[
    (-1, translatable("Default")),
    (30, "30"),
    (60, "60"),
    (75, "75"),
    (90, "90"),
    (120, "120"),
    (144, "144"),
    (165, "165"),
    (240, "240"),
    (360, "360"),
];

pub const SAVED_QUALITY_LEVELS: Choices = &[
    (0, translatable("Automatic")),
    (1, "1"),
    (2, "2"),
    (3, "3"),
    (4, "4"),
    (5, "5"),
    (6, "6"),
    (7, "7"),
    (8, "8"),
    (9, "9"),
    (10, "10"),
];

pub const OPTIMIZATION_MODES: Choices = &[
    (0, translatable("Performance")),
    (1, translatable("Balanced")),
    (2, translatable("Quality")),
];

pub const CAMERA_MOVEMENT_MODES: Choices = &[
    (0, translatable("Default")),
    (1, translatable("Classic")),
    (2, translatable("Follow")),
    (3, translatable("Orbital")),
    (4, translatable("Camera toggle")),
];

pub const CUSTOM_CAMERA_MODES: Choices = &[
    (0, translatable("Default")),
    (1, translatable("Classic")),
    (2, translatable("Follow")),
];

pub const MOVEMENT_MODES: Choices = &[
    (0, translatable("Default")),
    (1, translatable("Keyboard and mouse")),
    (2, translatable("Click to move")),
];

pub const CONTROL_MODES: Choices = &[
    (0, translatable("Classic")),
    (1, translatable("Mouse lock switch")),
];

pub const PEOPLE_PAGE_LAYOUTS: Choices = &[(0, translatable("Card")), (1, translatable("List"))];

pub const TEXT_SIZES: Choices = &[
    (1, translatable("Medium")),
    (2, translatable("Large")),
    (3, translatable("Larger")),
    (4, translatable("Largest")),
];

pub const VR_COMFORT_PRESETS: Choices = &[
    (0, translatable("Comfort")),
    (1, translatable("Normal")),
    (2, translatable("Expert")),
    (3, translatable("Custom")),
];
