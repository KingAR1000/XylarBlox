use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};

pub fn null_terminated(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub fn until_null(text: &[u16]) -> OsString {
    let length = text.iter().position(|&unit| unit == 0);
    OsString::from_wide(&text[..length.unwrap_or(text.len())])
}

pub fn copy_shortened(text: &str, destination: &mut [u16]) {
    destination.fill(0);
    let room = destination.len().saturating_sub(1);
    let mut used = 0;
    for character in text.chars() {
        let mut units = [0; 2];
        let encoded = character.encode_utf16(&mut units);
        if used + encoded.len() > room {
            break;
        }
        destination[used..used + encoded.len()].copy_from_slice(encoded);
        used += encoded.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_cut_between_characters_and_stays_terminated() {
        let mut short = [1; 4];
        copy_shortened("ab😀c", &mut short);
        assert_eq!(until_null(&short), "ab");
        copy_shortened("a😀c", &mut short);
        assert_eq!(until_null(&short), "a😀");
        assert_eq!(short[3], 0);
    }
}
