use gtk::prelude::*;
use gtk::{gio, glib};
use std::fs;
use std::path::{Path, PathBuf};

const MOUNTS: &str = "/proc/self/mounts";
const OWN_DISK_ACTIVITY: &str = "/proc/self/io";
const WRITTEN: &str = "write_bytes:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    pub name: String,
    pub free: u64,
    pub size: u64,
}

pub fn install_folder() -> PathBuf {
    super::paths::xylarblox_data_directory()
}

pub fn written_so_far() -> u64 {
    fs::read_to_string(OWN_DISK_ACTIVITY)
        .ok()
        .and_then(|activity| written_in(&activity))
        .unwrap_or_default()
}

pub fn disk_of(folder: &Path) -> Option<Disk> {
    let space = gio::File::for_path(folder)
        .query_filesystem_info("filesystem::size,filesystem::free", gio::Cancellable::NONE)
        .ok()?;
    Some(Disk {
        name: device_holding(folder, &fs::read_to_string(MOUNTS).ok()?)?,
        free: space.attribute_uint64("filesystem::free"),
        size: space.attribute_uint64("filesystem::size"),
    })
}

pub fn cancel(state: &crate::state::AppState) {
    if state.busy() {
        super::cancel_task(state);
    } else {
        super::video_themes::stop_waiting(state);
    }
}

fn written_in(activity: &str) -> Option<u64> {
    activity
        .lines()
        .find_map(|line| line.strip_prefix(WRITTEN))
        .and_then(|bytes| bytes.trim().parse().ok())
}

fn device_holding(folder: &Path, mounts: &str) -> Option<String> {
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(' ');
            Some((fields.next()?, fields.next()?))
        })
        .filter(|(_, mounted_at)| folder.starts_with(mounted_at))
        .max_by_key(|(_, mounted_at)| mounted_at.len())
        .map(|(device, _)| device.to_owned())
}

pub fn readable_size(bytes: u64) -> glib::GString {
    glib::format_size(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disk_is_the_one_mounted_closest_to_the_folder() {
        let mounts = "/dev/root / btrfs rw 0 0\n/dev/data /home ext4 rw 0 0\n";
        let device = |folder| device_holding(Path::new(folder), mounts);
        assert_eq!(device("/home/someone").as_deref(), Some("/dev/data"));
        assert_eq!(device("/homework").as_deref(), Some("/dev/root"));
    }

    #[test]
    fn written_bytes_are_read_from_the_kernel_report() {
        let activity = "read_bytes: 5\nwrite_bytes: 4096\ncancelled_write_bytes: 1\n";
        assert_eq!(written_in(activity), Some(4096));
        assert_eq!(written_in(""), None);
    }
}
