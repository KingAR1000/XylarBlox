use super::paths;
use crate::utils::create_parent_directory;
use anyhow::ensure;
use std::fs;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LocalFree};
use windows_sys::Win32::System::Power::{PowerGetActiveScheme, PowerSetActiveScheme};
use windows_sys::core::GUID;

const HIGH_PERFORMANCE: u128 = 0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c;
const ULTIMATE_PERFORMANCE: u128 = 0xe9a42b02_d5df_448d_aa00_03f14749eb61;

pub fn hold_fastest() -> anyhow::Result<()> {
    let current = active()?;
    if [HIGH_PERFORMANCE, ULTIMATE_PERFORMANCE].contains(&current) {
        return Ok(());
    }
    let remembered = plan_to_restore_file();
    create_parent_directory(&remembered)?;
    fs::write(&remembered, format!("{current:032x}"))?;
    if let Err(error) = activate(HIGH_PERFORMANCE) {
        fs::remove_file(&remembered)?;
        return Err(error);
    }
    Ok(())
}

pub fn release() -> anyhow::Result<()> {
    let remembered = plan_to_restore_file();
    let Ok(contents) = fs::read_to_string(&remembered) else {
        return Ok(());
    };
    let nobody_changed_it_since = active()? == HIGH_PERFORMANCE;
    if nobody_changed_it_since && let Ok(previous) = u128::from_str_radix(contents.trim(), 16) {
        activate(previous)?;
    }
    fs::remove_file(remembered)?;
    Ok(())
}

fn plan_to_restore_file() -> PathBuf {
    paths::xylarblox_data_directory().join("power-plan-to-restore")
}

fn active() -> anyhow::Result<u128> {
    let mut plan: *mut GUID = null_mut();
    let result = unsafe { PowerGetActiveScheme(null_mut(), &mut plan) };
    ensure!(
        result == ERROR_SUCCESS && !plan.is_null(),
        "Windows didn't say which power plan is on (error {result})"
    );
    let identifier = unsafe { *plan };
    unsafe { LocalFree(plan.cast()) };
    Ok(number_of(identifier))
}

fn activate(plan: u128) -> anyhow::Result<()> {
    let result = unsafe { PowerSetActiveScheme(null_mut(), &GUID::from_u128(plan)) };
    ensure!(
        result == ERROR_SUCCESS,
        "This computer doesn't offer that power plan (error {result})"
    );
    Ok(())
}

fn number_of(identifier: GUID) -> u128 {
    u128::from(identifier.data1) << 96
        | u128::from(identifier.data2) << 80
        | u128::from(identifier.data3) << 64
        | u128::from(u64::from_be_bytes(identifier.data4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_identifiers_survive_the_round_trip() {
        for plan in [HIGH_PERFORMANCE, ULTIMATE_PERFORMANCE] {
            assert_eq!(number_of(GUID::from_u128(plan)), plan);
        }
        assert_ne!(active().unwrap(), 0);
    }
}
