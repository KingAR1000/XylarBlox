use crate::localization::{tr, tr_format};
use crate::state::AppState;
use gio::prelude::*;
use gtk::gio;
use nix::libc;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub struct Report {
    pub status: Option<ExitStatus>,
    pub elapsed: Duration,
    usage: Option<(f64, u64)>,
}

pub fn wait(child: &mut Child, started: Instant, measure: bool) -> Report {
    let mut usage = None;
    let mut status = None;
    if measure {
        let mut info = std::mem::MaybeUninit::<libc::rusage>::uninit();
        let mut raw = 0;
        let pid = child.id() as i32;
        loop {
            let result = unsafe { libc::wait4(pid, &mut raw, 0, info.as_mut_ptr()) };
            if result == pid {
                let info = unsafe { info.assume_init() };
                let seconds = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
                usage = Some((
                    seconds(info.ru_utime) + seconds(info.ru_stime),
                    info.ru_maxrss as u64,
                ));
                status = Some(ExitStatus::from_raw(raw));
                break;
            }
            if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                break;
            }
        }
    }
    let status = status.or_else(|| child.wait().ok());
    Report {
        status,
        elapsed: started.elapsed(),
        usage,
    }
}

impl Report {
    fn summary(&self, runtime: &str) -> String {
        let seconds = self.elapsed.as_secs();
        let mut summary = format!(
            "{runtime} · {:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
        if let Some((cpu, rss)) = self.usage
            && !self.elapsed.is_zero()
        {
            let stats = tr_format!(
                "Average CPU {cpu}% · Peak RAM {ram} MiB",
                cpu = format!("{:.1}", cpu * 100.0 / self.elapsed.as_secs_f64()),
                ram = rss.div_ceil(1024)
            );
            summary.push_str(&format!("\n{stats}"));
        }
        summary
    }

    pub fn show(&self, state: &AppState, runtime: &str) {
        let summary = self.summary(runtime);
        state.set_last_report(summary.as_str());
        if let Some(app) = gio::Application::default() {
            let note = gio::Notification::new(tr("Session report"));
            note.set_body(Some(&summary));
            app.send_notification(Some("session-report"), &note);
        }
    }

    pub fn analyze(&self, log: &str) -> String {
        let hint = diagnosis(log)
            .unwrap_or_else(|| tr("Unexpected exit. Check the logs or try again without mods."));
        let Some(status) = self.status else {
            return hint.to_owned();
        };
        if let Some(signal) = status.signal() {
            let name = nix::sys::signal::Signal::try_from(signal)
                .map(|s| s.as_str().to_owned())
                .unwrap_or_else(|_| signal.to_string());
            return format!("{hint}\n{name}");
        }
        if let Some(code) = status.code().filter(|&code| code != 0) {
            let detail = tr_format!("Exit code {code}", code = code);
            return format!("{hint}\n{detail}");
        }
        hint.to_owned()
    }
}

pub fn diagnosis(log: &str) -> Option<&'static str> {
    let lower = log.to_ascii_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));
    let message = if has(&[
        "vk_error_device_lost",
        "vk_error_incompatible_driver",
        "egl_not_initialized",
        "glx_bad_context",
        "failed to initialize vulkan",
    ]) {
        tr("Graphics failed. Update your drivers or try another renderer.")
    } else if has(&[
        "out of memory",
        "std::bad_alloc",
        "cannot allocate memory",
        "egl_bad_alloc",
        "vk_error_out_of_host_memory",
        "vk_error_out_of_device_memory",
    ]) {
        tr("Memory allocation failed. Close other apps and check your memory limit.")
    } else if has(&["no space left on device", "disk full"]) {
        tr("The disk is full. Free some space and try again.")
    } else if has(&[
        "error while loading shared libraries",
        "library not loaded:",
        "invalid elf header",
        "undefined symbol:",
    ]) {
        tr("A library failed to load. Repair the runtime or check system dependencies.")
    } else if [
        "error code: 262",
        "disconnect reason received: 262",
        "error code 262",
        "disconnect reason: 262",
    ]
    .iter()
    .any(|&marker| {
        lower
            .split(marker)
            .skip(1)
            .any(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
    }) {
        tr("Connection interrupted (262). Check your network and update the runtime.")
    } else {
        return None;
    };
    Some(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explains_specific_failures_without_echoing_input() {
        for line in [
            "VK_ERROR_DEVICE_LOST",
            "Cannot allocate memory",
            "No space left on device",
            "Library not loaded: x",
            "Error Code: 262",
        ] {
            let text = diagnosis(&format!("private {line}"));
            assert!(!text.unwrap().contains("private"));
        }
        assert_eq!(diagnosis("loaded 262 items"), None);
        assert_eq!(diagnosis("Error code: 2620"), None);
    }
    #[test]
    fn single_core_percent_and_peak_memory_use_wall_time_and_kib() {
        let report = Report {
            status: None,
            elapsed: Duration::from_secs(10),
            usage: Some((14.7, 2048)),
        };
        let text = report.summary("Android");
        for value in ["00:00:10", "147.0", "2 MiB"] {
            assert!(text.contains(value));
        }
    }
    #[test]
    fn measured_child_preserves_real_exit_status() {
        let mut child = std::process::Command::new("sh")
            .args(["-c", "exit 17"])
            .spawn()
            .unwrap();
        let result = wait(&mut child, Instant::now(), true);
        assert_eq!(result.status.unwrap().code(), Some(17));
        assert!(result.usage.is_some());
    }
}
