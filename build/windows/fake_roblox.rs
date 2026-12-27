#![windows_subsystem = "windows"]

use std::fs;
use std::path::PathBuf;
use std::ptr::null_mut;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: *mut u8, text: *const u16, title: *const u16, style: u32) -> i32;
}

fn main() {
    let roblox = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Roblox");
    let logs = roblox.join("logs");
    fs::create_dir_all(&logs).unwrap();
    fs::write(
        logs.join("0.700.0.1_20261227T000000Z_Player_FAKE1_last.log"),
        "1,6 [FLog::Graphics] started\n2,6 [FLog::Output] ! Joining game 'fake-job' place 1818 at 10.0.0.1\n",
    )
    .unwrap();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    fs::write(roblox.join("arguments.txt"), arguments.join("\n")).unwrap();

    let text: Vec<u16> = "Roblox\0".encode_utf16().collect();
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), text.as_ptr(), 0) };
}
