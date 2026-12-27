#[derive(Debug, Default, Clone)]
pub struct Facts {
    pub screens: Vec<Screen>,
    pub game_mode_is_off: bool,
    pub records_in_background: bool,
    pub runs_on_battery: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub name: String,
    pub refresh_rate: u32,
    pub fastest_refresh_rate: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub title: String,
    pub explanation: &'static str,
    pub settings_page: &'static str,
}

const SMALLEST_REFRESH_RATE_GAIN: u32 = 5;

pub fn suggestions(facts: &Facts) -> Vec<Suggestion> {
    let mut suggestions: Vec<Suggestion> = facts
        .screens
        .iter()
        .filter(|screen| {
            screen.fastest_refresh_rate >= screen.refresh_rate + SMALLEST_REFRESH_RATE_GAIN
        })
        .map(|screen| Suggestion {
            title: format!(
                "{} runs at {} Hz and can do {} Hz",
                screen.name, screen.refresh_rate, screen.fastest_refresh_rate
            ),
            explanation: "You can't see more frames per second than your screen shows. Raise it under Advanced display",
            settings_page: "ms-settings:display-advanced",
        })
        .collect();
    if facts.records_in_background {
        suggestions.push(Suggestion {
            title: "Windows is recording your games".to_owned(),
            explanation: "\"Record what happened\" keeps the graphics card busy the whole time you play",
            settings_page: "ms-settings:gaming-gamedvr",
        });
    }
    if facts.game_mode_is_off {
        suggestions.push(Suggestion {
            title: "Game Mode is off".to_owned(),
            explanation: "With it on, Windows holds back updates and other programs while you play",
            settings_page: "ms-settings:gaming-gamemode",
        });
    }
    if facts.runs_on_battery {
        suggestions.push(Suggestion {
            title: "This computer runs on its battery".to_owned(),
            explanation: "Most laptops are slower until you plug them in",
            settings_page: "ms-settings:powersleep",
        });
    }
    suggestions
}

#[cfg(windows)]
pub use facts::look_around;

#[cfg(windows)]
mod facts {
    use super::{Facts, Screen};
    use crate::backend::registry::{self, HKEY_CURRENT_USER};
    use std::ptr::null;
    use windows_sys::Win32::Graphics::Gdi::{
        DEVMODEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS,
        EnumDisplayDevicesW, EnumDisplaySettingsW,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    const ON_BATTERY: u8 = 0;

    pub fn look_around() -> Facts {
        let setting = |key: &str, value: &str| registry::number(HKEY_CURRENT_USER, key, value);
        Facts {
            screens: screens(),
            game_mode_is_off: setting(r"Software\Microsoft\GameBar", "AutoGameModeEnabled")
                == Some(0),
            records_in_background: setting(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "HistoricalCaptureEnabled",
            ) == Some(1),
            runs_on_battery: runs_on_battery(),
        }
    }

    fn runs_on_battery() -> bool {
        let mut status = SYSTEM_POWER_STATUS::default();
        let known = unsafe { GetSystemPowerStatus(&mut status) } != 0;
        known && status.ACLineStatus == ON_BATTERY
    }

    fn screens() -> Vec<Screen> {
        (0..)
            .map_while(display_device)
            .filter(|device| device.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0)
            .enumerate()
            .filter_map(|(position, device)| {
                let current = display_mode(&device, ENUM_CURRENT_SETTINGS)?;
                let size = |mode: &DEVMODEW| (mode.dmPelsWidth, mode.dmPelsHeight);
                let fastest = (0..)
                    .map_while(|index| display_mode(&device, index))
                    .filter(|mode| size(mode) == size(&current))
                    .map(|mode| mode.dmDisplayFrequency)
                    .max()?;
                Some(Screen {
                    name: format!("Screen {}", position + 1),
                    refresh_rate: current.dmDisplayFrequency,
                    fastest_refresh_rate: fastest,
                })
            })
            .collect()
    }

    fn display_device(index: u32) -> Option<DISPLAY_DEVICEW> {
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let exists = unsafe { EnumDisplayDevicesW(null(), index, &mut device, 0) } != 0;
        exists.then_some(device)
    }

    fn display_mode(device: &DISPLAY_DEVICEW, index: u32) -> Option<DEVMODEW> {
        let mut mode = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let exists =
            unsafe { EnumDisplaySettingsW(device.DeviceName.as_ptr(), index, &mut mode) } != 0;
        exists.then_some(mode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(refresh_rate: u32, fastest_refresh_rate: u32) -> Screen {
        Screen {
            name: "Screen 1".to_owned(),
            refresh_rate,
            fastest_refresh_rate,
        }
    }

    #[test]
    fn only_a_screen_that_can_go_faster_is_mentioned() {
        let facts = Facts {
            screens: vec![screen(60, 144), screen(59, 60), screen(144, 144)],
            ..Facts::default()
        };
        let suggestions = suggestions(&facts);
        assert_eq!(suggestions.len(), 1);
        assert_eq!(
            suggestions[0].title,
            "Screen 1 runs at 60 Hz and can do 144 Hz"
        );
    }

    #[test]
    fn a_computer_that_is_set_up_well_gets_no_advice() {
        assert!(suggestions(&Facts::default()).is_empty());
        let everything = Facts {
            screens: Vec::new(),
            game_mode_is_off: true,
            records_in_background: true,
            runs_on_battery: true,
        };
        assert_eq!(suggestions(&everything).len(), 3);
    }

    #[cfg(windows)]
    #[test]
    fn looking_around_works_on_this_computer() {
        for screen in look_around().screens {
            assert!(screen.fastest_refresh_rate >= screen.refresh_rate);
        }
    }
}
