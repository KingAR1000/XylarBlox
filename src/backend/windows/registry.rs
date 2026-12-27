use super::text::{null_terminated, until_null};
use std::ffi::OsString;
use std::io;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
pub use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows_sys::Win32::System::Registry::{
    REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};

pub fn text(root: HKEY, key: &str, value: &str) -> Option<OsString> {
    let key = null_terminated(key);
    let value = null_terminated(value);
    let read = |buffer: *mut u16, size: &mut u32| unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.cast(),
            size,
        )
    };

    let mut size = 0;
    if read(null_mut(), &mut size) != ERROR_SUCCESS {
        return None;
    }
    let mut buffer = vec![0_u16; size.div_ceil(2) as usize];
    (read(buffer.as_mut_ptr(), &mut size) == ERROR_SUCCESS).then(|| until_null(&buffer))
}

pub fn number(root: HKEY, key: &str, value: &str) -> Option<u32> {
    let key = null_terminated(key);
    let value = null_terminated(value);
    let mut number = 0_u32;
    let mut size = size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut number).cast(),
            &mut size,
        )
    };
    (result == ERROR_SUCCESS).then_some(number)
}

pub fn set_user_text(key: &str, value: &str, text: &str) -> io::Result<()> {
    let key = null_terminated(key);
    let value = null_terminated(value);
    let text = null_terminated(text);
    succeeded(unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            REG_SZ,
            text.as_ptr().cast(),
            size_of_val(text.as_slice()) as u32,
        )
    })
}

pub fn delete_user_value(key: &str, value: &str) -> io::Result<()> {
    let key = null_terminated(key);
    let value = null_terminated(value);
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        code => succeeded(code),
    }
}

fn succeeded(code: u32) -> io::Result<()> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_values_windows_always_has() {
        let version = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        assert!(text(HKEY_LOCAL_MACHINE, version, "ProductName").is_some());
        assert!(text(HKEY_LOCAL_MACHINE, version, "XylarBloxMissing").is_none());
        assert_eq!(
            number(HKEY_LOCAL_MACHINE, version, "CurrentMajorVersionNumber"),
            Some(10)
        );
    }

    #[test]
    fn writes_and_deletes_the_users_own_values() {
        let key = r"Software\XylarBloxTests";
        set_user_text(key, "Größe", "\"C:\\a b.exe\" %1").unwrap();
        assert_eq!(
            text(HKEY_CURRENT_USER, key, "Größe").unwrap(),
            "\"C:\\a b.exe\" %1"
        );
        delete_user_value(key, "Größe").unwrap();
        delete_user_value(key, "Größe").unwrap();
        assert!(text(HKEY_CURRENT_USER, key, "Größe").is_none());
    }
}
