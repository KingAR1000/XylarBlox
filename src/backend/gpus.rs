use super::background::run_quietly;
use crate::state::{AUTOMATIC_GPU, AppState};
use anyhow::Context;
use ash::vk;
use gtk::glib;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

thread_local! {
    static LISTING_HAS_STARTED: Cell<bool> = const { Cell::new(false) };
    static DISCRETE_GPUS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static GPUS_UNABLE_TO_DRAW_WITH_VULKAN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

const OLDER_BUILT_IN_AMD_DRIVERS: [&str; 2] = ["RADV RENOIR", "RADV RAVEN"];

const NVIDIA_VENDOR: &str = "10de:";
const BETWEEN_LOOKS_AT_THE_WINDOWS: Duration = Duration::from_millis(20);
const FRAMES_UNTIL_THE_FIRST_IS_ON_SCREEN: i64 = 3;
const LONGEST_WAIT_FOR_A_WINDOW: Duration = Duration::from_secs(1);

struct Gpu {
    label: String,
    is_discrete: bool,
    runs_roblox_shaders: bool,
}

pub fn list_once_the_window_is_drawn(state: &AppState) {
    let state = state.clone();
    let started = Instant::now();
    glib::timeout_add_local(BETWEEN_LOOKS_AT_THE_WINDOWS, move || {
        if LISTING_HAS_STARTED.get() {
            return glib::ControlFlow::Break;
        }
        if a_window_is_drawn() || started.elapsed() >= LONGEST_WAIT_FOR_A_WINDOW {
            refresh(&state);
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

fn a_window_is_drawn() -> bool {
    gtk::Window::list_toplevels()
        .iter()
        .filter_map(|window| window.frame_clock())
        .any(|clock| clock.frame_counter() >= FRAMES_UNTIL_THE_FIRST_IS_ON_SCREEN)
}

pub fn list_before_launching(state: &AppState) {
    if !LISTING_HAS_STARTED.replace(true)
        || state
            .available_gpus()
            .iter()
            .all(|gpu| gpu == AUTOMATIC_GPU)
    {
        show(state, vulkan_gpus());
    }
}

fn refresh(state: &AppState) {
    LISTING_HAS_STARTED.set(true);
    let state = state.clone();
    run_quietly(vulkan_gpus, move |gpus| show(&state, gpus));
}

fn show(state: &AppState, gpus: anyhow::Result<Vec<Gpu>>) {
    match gpus {
        Ok(gpus) => {
            DISCRETE_GPUS.set(
                gpus.iter()
                    .filter(|gpu| gpu.is_discrete)
                    .map(|gpu| gpu.label.clone())
                    .collect(),
            );
            GPUS_UNABLE_TO_DRAW_WITH_VULKAN.set(
                gpus.iter()
                    .filter(|gpu| !gpu.runs_roblox_shaders)
                    .map(|gpu| gpu.label.clone())
                    .collect(),
            );
            state.set_available_gpus(
                std::iter::once(AUTOMATIC_GPU.to_owned())
                    .chain(gpus.into_iter().map(|gpu| gpu.label))
                    .collect::<Vec<_>>(),
            );
        }
        Err(error) => eprintln!("Couldn't list the Vulkan GPUs: {error:#}"),
    }
}

pub fn is_discrete(chosen_gpu: &str) -> bool {
    DISCRETE_GPUS.with_borrow(|discrete_gpus| is_discrete_among(discrete_gpus, chosen_gpu))
}

fn is_discrete_among(discrete_gpus: &[String], chosen_gpu: &str) -> bool {
    if chosen_gpu == AUTOMATIC_GPU {
        !discrete_gpus.is_empty()
    } else {
        discrete_gpus.iter().any(|gpu| gpu == chosen_gpu)
    }
}

pub fn are_all_older_built_in_amd(available_gpus: &[String]) -> bool {
    let mut gpus = available_gpus
        .iter()
        .filter(|gpu| *gpu != AUTOMATIC_GPU)
        .peekable();
    gpus.peek().is_some()
        && gpus.all(|gpu| {
            OLDER_BUILT_IN_AMD_DRIVERS
                .iter()
                .any(|driver| gpu.contains(driver))
        })
}

pub fn iris_pro_5200_selected(available: &[String], chosen: &str) -> bool {
    let iris = |name: &str| name.contains("Iris(R) Pro Graphics 5200 (HSW GT3)");
    if chosen != AUTOMATIC_GPU && available.iter().any(|gpu| gpu == chosen) {
        return iris(chosen);
    }
    let mut cards = available
        .iter()
        .filter(|gpu| *gpu != AUTOMATIC_GPU)
        .peekable();
    cards.peek().is_some() && cards.all(|gpu| iris(gpu))
}

pub fn cannot_draw_with_vulkan(available_gpus: &[String], chosen_gpu: &str) -> bool {
    GPUS_UNABLE_TO_DRAW_WITH_VULKAN
        .with_borrow(|unable| cannot_draw_among(unable, available_gpus, chosen_gpu))
}

fn cannot_draw_among(unable: &[String], available_gpus: &[String], chosen_gpu: &str) -> bool {
    if chosen_gpu != AUTOMATIC_GPU && available_gpus.iter().any(|gpu| gpu == chosen_gpu) {
        return unable.iter().any(|gpu| gpu == chosen_gpu);
    }
    let mut gpus = available_gpus
        .iter()
        .filter(|gpu| *gpu != AUTOMATIC_GPU)
        .peekable();
    gpus.peek().is_some() && gpus.all(|gpu| unable.contains(gpu))
}

pub fn has_nvidia(available_gpus: &[String]) -> bool {
    available_gpus
        .iter()
        .filter_map(|gpu| device_select_value(gpu))
        .any(|ids| ids.starts_with(NVIDIA_VENDOR))
}

pub fn opengl_environment(
    chosen_gpu: &str,
    prefers_the_separate_card: bool,
) -> Vec<(&'static str, String)> {
    DISCRETE_GPUS.with_borrow(|discrete_gpus| {
        let card = if chosen_gpu == AUTOMATIC_GPU {
            discrete_gpus
                .first()
                .filter(|_| prefers_the_separate_card)
                .map(String::as_str)
        } else {
            Some(chosen_gpu)
        };
        card.and_then(device_select_value)
            .map(opengl_environment_for)
            .unwrap_or_default()
    })
}

fn opengl_environment_for(ids: &str) -> Vec<(&'static str, String)> {
    if ids.starts_with(NVIDIA_VENDOR) {
        vec![
            ("__NV_PRIME_RENDER_OFFLOAD", "1".to_owned()),
            ("__GLX_VENDOR_LIBRARY_NAME", "nvidia".to_owned()),
        ]
    } else {
        vec![("DRI_PRIME", ids.to_owned())]
    }
}

pub fn plays_on_nvidia(chosen_gpu: &str) -> bool {
    opengl_environment(chosen_gpu, true)
        .iter()
        .any(|(_, value)| value == "nvidia")
}

pub fn device_select_value(gpu: &str) -> Option<&str> {
    gpu.strip_suffix(')')?.rsplit_once(" (").map(|(_, ids)| ids)
}

fn vulkan_gpus() -> anyhow::Result<Vec<Gpu>> {
    let entry = unsafe { ash::Entry::load() }.context("Vulkan isn't installed")?;
    let application = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
    let instance = unsafe {
        entry.create_instance(
            &vk::InstanceCreateInfo::default().application_info(&application),
            None,
        )
    }?;
    let devices = unsafe { instance.enumerate_physical_devices() };
    let gpus = devices.map(|devices| {
        devices
            .into_iter()
            .map(|device| {
                let properties = unsafe { instance.get_physical_device_properties(device) };
                (device, properties)
            })
            .filter(|(_, properties)| properties.device_type != vk::PhysicalDeviceType::CPU)
            .map(|(device, properties)| Gpu {
                label: gpu_label(&properties),
                is_discrete: properties.device_type == vk::PhysicalDeviceType::DISCRETE_GPU,
                runs_roblox_shaders: properties.api_version >= vk::API_VERSION_1_1
                    && has_byte_sized_storage(&instance, device),
            })
            .collect()
    });
    unsafe { instance.destroy_instance(None) };
    Ok(gpus?)
}

fn has_byte_sized_storage(instance: &ash::Instance, device: vk::PhysicalDevice) -> bool {
    let mut byte_storage = vk::PhysicalDevice8BitStorageFeatures::default();
    let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut byte_storage);
    unsafe { instance.get_physical_device_features2(device, &mut features) };
    byte_storage.storage_buffer8_bit_access == vk::TRUE
}

fn gpu_label(properties: &vk::PhysicalDeviceProperties) -> String {
    let name = properties
        .device_name_as_c_str()
        .map_or_else(|_| "Unknown GPU".into(), |name| name.to_string_lossy());
    format!(
        "{name} ({:04x}:{:04x})",
        properties.vendor_id, properties.device_id
    )
}

#[cfg(test)]
mod tests {
    use super::{
        Gpu, are_all_older_built_in_amd, cannot_draw_among, device_select_value, has_nvidia,
        is_discrete_among, opengl_environment_for, show,
    };
    use crate::backend::{Client, renderer_for};
    use crate::state::{AppState, Renderer};
    use gtk::glib;

    #[test]
    fn iris_fallback_only_changes_automatic_player_rendering() {
        let state: AppState = glib::Object::new();
        let iris = "Intel(R) Iris(R) Pro Graphics 5200 (HSW GT3) (8086:0d26)".to_owned();
        let other = "Intel(R) Arc (8086:56a0)".to_owned();
        state.set_available_gpus(vec!["Automatic".to_owned(), iris.clone()]);
        state.set_renderer(Renderer::Automatic);
        assert_eq!(renderer_for(&state, Client::Player), Renderer::OpenGl);
        assert_eq!(renderer_for(&state, Client::Studio), Renderer::Metal);
        state.set_renderer(Renderer::Metal);
        assert_eq!(renderer_for(&state, Client::Player), Renderer::Metal);
        let mixed = [iris.clone(), other.clone()];
        assert!(!super::iris_pro_5200_selected(&mixed, "Automatic"));
        assert!(!super::iris_pro_5200_selected(&mixed, &other));
        assert!(super::iris_pro_5200_selected(&mixed, &iris));
    }

    #[test]
    fn opengl_is_sent_to_the_exact_card() {
        assert_eq!(
            opengl_environment_for("1002:747e"),
            [("DRI_PRIME", "1002:747e".to_owned())]
        );
        assert!(
            opengl_environment_for("10de:2f04")
                .iter()
                .all(|(name, _)| *name != "DRI_PRIME")
        );
    }

    #[test]
    fn a_card_without_the_needed_vulkan_is_only_avoided_when_it_would_be_used() {
        let haswell = "Intel(R) HD Graphics 4600 (HSW GT2) (8086:0412)".to_owned();
        let nvidia = "NVIDIA GeForce RTX 5070 (10de:2f04)".to_owned();
        let unable = [haswell.clone()];
        let alone = ["Automatic".to_owned(), haswell.clone()];
        let both = ["Automatic".to_owned(), haswell.clone(), nvidia.clone()];
        assert!(cannot_draw_among(&unable, &alone, "Automatic"));
        assert!(cannot_draw_among(&unable, &alone, "A card taken out (1:2)"));
        assert!(!cannot_draw_among(&unable, &both, "Automatic"));
        assert!(!cannot_draw_among(&unable, &both, &nvidia));
        assert!(cannot_draw_among(&unable, &both, &haswell));
        assert!(!cannot_draw_among(&[], &alone, "Automatic"));
        assert!(!cannot_draw_among(&unable, &[], "Automatic"));
    }

    #[test]
    fn the_player_gets_opengl_where_vulkan_would_leave_the_window_empty() {
        for (runs_roblox_shaders, expected) in [(false, Renderer::OpenGl), (true, Renderer::Metal)]
        {
            let state: AppState = glib::Object::new();
            show(
                &state,
                Ok(vec![Gpu {
                    label: "Intel(R) HD Graphics 4600 (HSW GT2) (8086:0412)".to_owned(),
                    is_discrete: false,
                    runs_roblox_shaders,
                }]),
            );
            for chosen in [Renderer::Automatic, Renderer::Metal] {
                state.set_renderer(chosen);
                assert_eq!(renderer_for(&state, Client::Player), expected);
            }
            assert_eq!(renderer_for(&state, Client::Studio), Renderer::Metal);
        }
    }

    #[test]
    fn nvidia_cards_are_told_apart_by_their_vendor() {
        let amd = "AMD Radeon Graphics (RADV RENOIR) (1002:15e7)".to_owned();
        let nvidia = "NVIDIA GeForce RTX 5070 (10de:2f04)".to_owned();
        assert!(!has_nvidia(&["Automatic".to_owned(), amd.clone()]));
        assert!(has_nvidia(&["Automatic".to_owned(), amd, nvidia]));
    }

    #[test]
    fn knows_whether_the_game_gets_a_card_of_its_own() {
        let card = "AMD Radeon RX 7800 XT (RADV NAVI32) (1002:747e)";
        let built_in = "AMD Radeon Graphics (RADV RENOIR) (1002:15e7)";
        let discrete = [card.to_owned()];
        assert!(is_discrete_among(&discrete, "Automatic"));
        assert!(is_discrete_among(&discrete, card));
        assert!(!is_discrete_among(&discrete, built_in));
        assert!(!is_discrete_among(&[], "Automatic"));
    }

    #[test]
    fn one_separate_card_is_enough_to_not_be_all_built_in() {
        let gpus = |names: &[&str]| {
            names
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        let renoir = "AMD Radeon Graphics (RADV RENOIR) (1002:15e7)";
        let separate = "AMD Radeon RX 7800 XT (RADV NAVI32) (1002:747e)";
        assert!(are_all_older_built_in_amd(&gpus(&["Automatic", renoir])));
        assert!(!are_all_older_built_in_amd(&gpus(&[
            "Automatic",
            renoir,
            separate
        ])));
        assert!(!are_all_older_built_in_amd(&gpus(&["Automatic"])));
        assert!(!are_all_older_built_in_amd(&[]));
    }

    #[test]
    fn reads_the_vendor_and_device_from_the_label() {
        assert_eq!(
            device_select_value("AMD Radeon RX 7800 XT (RADV NAVI32) (1002:747e)"),
            Some("1002:747e")
        );
        assert_eq!(device_select_value("Automatic"), None);
    }
}
