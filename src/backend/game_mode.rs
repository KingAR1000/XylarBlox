use super::background::run_quietly;
use super::core_pinning::Cores;
use crate::utils::{find_in_path, is_running_in_flatpak};
use anyhow::Context;
use gtk::gio;
use gtk::prelude::*;
use std::cell::RefCell;
use std::fs;
use std::path::Path;

pub const WRAPPER: &str = "gamemoderun";
const DAEMON: &str = "gamemoded";
const LONGEST_WAIT_MS: i32 = 5000;
const LOWEST_ACCEPTANCE: i32 = 0;
const JOIN_ITS_GROUP: &str = "sudo usermod -aG gamemode $USER";

struct Service {
    name: &'static str,
    object: &'static str,
    interface: &'static str,
}

const DIRECT: Service = Service {
    name: "com.feralinteractive.GameMode",
    object: "/com/feralinteractive/GameMode",
    interface: "com.feralinteractive.GameMode",
};
const THROUGH_THE_PORTAL: Service = Service {
    name: "org.freedesktop.portal.Desktop",
    object: "/org/freedesktop/portal/desktop",
    interface: "org.freedesktop.portal.GameMode",
};

impl Service {
    fn reachable() -> &'static Self {
        if is_running_in_flatpak() {
            &THROUGH_THE_PORTAL
        } else {
            &DIRECT
        }
    }

    fn ask(&self, method: &str, process: i32) -> anyhow::Result<i32> {
        let reply = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)?.call_sync(
            Some(self.name),
            self.object,
            self.interface,
            method,
            Some(&(process,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            LONGEST_WAIT_MS,
            gio::Cancellable::NONE,
        )?;
        let (answer,) = reply.get::<(i32,)>().context("Unexpected reply")?;
        anyhow::ensure!(answer >= LOWEST_ACCEPTANCE, "GameMode refused {method}");
        Ok(answer)
    }
}

thread_local! {
    static PLAYING: RefCell<Option<i32>> = const { RefCell::new(None) };
}

pub fn start_for(process: i32) {
    PLAYING.replace(Some(process));
    run_quietly(
        move || register(process),
        move |answer| match answer {
            Ok(_) if PLAYING.with_borrow(|playing| *playing != Some(process)) => leave(process),
            Ok(Registration::Active) => {}
            Ok(Registration::GivenUpForAllCores) => {
                PLAYING.take();
                eprintln!("Playing without GameMode: it kept Roblox on a few processor cores");
            }
            Err(error) => eprintln!("Playing without GameMode: {error:#}"),
        },
    );
}

enum Registration {
    Active,
    GivenUpForAllCores,
}

fn register(process: i32) -> anyhow::Result<Registration> {
    let service = Service::reachable();
    let cores_before = Cores::allowed_for(process);
    service.ask("RegisterGame", process)?;
    match cores_before {
        Some(cores) if cores.were_reduced_for(process) => {
            service.ask("UnregisterGame", process)?;
            cores.give_back_to(process);
            Ok(Registration::GivenUpForAllCores)
        }
        _ => Ok(Registration::Active),
    }
}

pub fn stop() {
    if let Some(process) = PLAYING.take() {
        leave(process);
    }
}

fn leave(process: i32) {
    run_quietly(
        move || Service::reachable().ask("UnregisterGame", process),
        |_| {},
    );
}

pub fn check_installed(when_known: impl FnOnce(bool) + 'static) {
    run_quietly(
        || {
            Ok(if is_running_in_flatpak() {
                THROUGH_THE_PORTAL
                    .ask("QueryStatus", std::process::id() as i32)
                    .is_ok()
            } else {
                find_in_path(DAEMON).is_some()
            })
        },
        |installed| when_known(installed.unwrap_or(false)),
    );
}

pub fn install_command() -> Option<String> {
    let release = ["/run/host/os-release", "/etc/os-release"]
        .into_iter()
        .find_map(|file| fs::read_to_string(file).ok())?;
    install_command_on(&release, Path::new("/run/ostree-booted").exists())
}

fn install_command_on(release: &str, is_image_based: bool) -> Option<String> {
    let value_of = |key: &str| {
        release
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .unwrap_or_default()
            .trim_matches('"')
    };
    let install = value_of("ID")
        .split_whitespace()
        .chain(value_of("ID_LIKE").split_whitespace())
        .find_map(|system| match system {
            "arch" => Some("sudo pacman -S --needed gamemode"),
            "fedora" if is_image_based => Some("rpm-ostree install --idempotent gamemode"),
            "fedora" => Some("sudo dnf install gamemode"),
            "debian" | "ubuntu" => Some("sudo apt install gamemode"),
            "suse" | "opensuse" => Some("sudo zypper install gamemode"),
            "gentoo" => Some("sudo emerge --noreplace games-util/gamemode"),
            _ => None,
        })?;
    Some(format!("{install} && {JOIN_ITS_GROUP}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_gets_its_own_command() {
        let command = |release| install_command_on(release, false).unwrap_or_default();
        assert!(command("ID=cachyos\nID_LIKE=arch\n").starts_with("sudo pacman"));
        assert!(command("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n").starts_with("sudo apt"));
        assert!(command("ID=fedora\n").starts_with("sudo dnf"));
        assert!(
            command("ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n")
                .starts_with("sudo zypper")
        );
        assert_eq!(install_command_on("ID=nixos\n", false), None);
        assert!(
            install_command_on("ID=bazzite\nID_LIKE=\"fedora\"\n", true)
                .unwrap()
                .starts_with("rpm-ostree")
        );
    }
}
