use super::text::null_terminated;
use std::ptr::{null, null_mut};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const HIGHEST_FAILURE_CODE: isize = 32;

pub fn open_uri(uri: &str) -> anyhow::Result<()> {
    let verb = null_terminated("open");
    let uri = null_terminated(uri);
    let code = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            uri.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    anyhow::ensure!(
        code > HIGHEST_FAILURE_CODE,
        "Windows couldn't open the page (error {code})."
    );
    Ok(())
}
