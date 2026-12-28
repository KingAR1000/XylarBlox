use super::{Choice, FastFlagValue, FastFlags};
use crate::localization::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "XylarBloxGraphicsApi")]
#[serde(rename_all = "snake_case")]
pub enum GraphicsApi {
    #[default]
    Automatic,
    Direct3D11,
    Vulkan,
    #[serde(rename = "opengl")]
    OpenGl,
}

impl Choice for GraphicsApi {
    const ALL: &'static [Self] = &[
        Self::Automatic,
        Self::Direct3D11,
        Self::Vulkan,
        Self::OpenGl,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => tr("Automatic"),
            Self::Direct3D11 => "Direct3D 11",
            Self::Vulkan => "Vulkan",
            Self::OpenGl => "OpenGL",
        }
    }
}

impl GraphicsApi {
    fn flag(self) -> Option<&'static str> {
        match self {
            Self::Automatic => None,
            Self::Direct3D11 => Some("FFlagDebugGraphicsPreferD3D11"),
            Self::Vulkan => Some("FFlagDebugGraphicsPreferVulkan"),
            Self::OpenGl => Some("FFlagDebugGraphicsPreferOpenGL"),
        }
    }

    pub fn applied_to(self, mut flags: FastFlags) -> FastFlags {
        let Some(chosen) = self.flag() else {
            return flags;
        };
        for other in Self::ALL.iter().filter_map(|api| api.flag()) {
            flags.0.remove(other);
        }
        flags.with(chosen, Some(FastFlagValue::Toggle(true)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_api_replaces_the_flags_of_the_others() {
        let on = Some(FastFlagValue::Toggle(true));
        let flags = FastFlags::default()
            .with("FFlagDebugGraphicsPreferOpenGL", on.clone())
            .with("FFlagDebugSkyGray", on.clone());

        let vulkan = GraphicsApi::Vulkan.applied_to(flags.clone());
        assert_eq!(vulkan.get("FFlagDebugGraphicsPreferVulkan"), on);
        assert_eq!(vulkan.get("FFlagDebugGraphicsPreferOpenGL"), None);
        assert_eq!(vulkan.get("FFlagDebugSkyGray"), on);
        assert_eq!(GraphicsApi::Automatic.applied_to(flags.clone()), flags);
    }
}
