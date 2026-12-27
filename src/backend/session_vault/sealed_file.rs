use anyhow::Context;
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

pub const KEY_BYTES: usize = 32;
const FORMAT: &[u8] = b"XYLARBLOX-SESSION-1";
const SIGNED_IN: u8 = 1;
const SIGNED_OUT: u8 = 0;
const HEADER_BYTES: usize = FORMAT.len() + 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedFile {
    pub user: String,
    pub name: String,
    pub contents: Vec<u8>,
}

pub fn random_key() -> anyhow::Result<[u8; KEY_BYTES]> {
    random_bytes()
}

pub fn sealed(
    files: &[SavedFile],
    holds_a_sign_in: bool,
    key: &[u8; KEY_BYTES],
) -> anyhow::Result<Vec<u8>> {
    let mut document = FORMAT.to_vec();
    document.push(if holds_a_sign_in {
        SIGNED_IN
    } else {
        SIGNED_OUT
    });
    let nonce: [u8; NONCE_LEN] = random_bytes()?;
    let mut contents = serde_json::to_vec(files)?;
    cipher(key)
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&document),
            &mut contents,
        )
        .ok()
        .context("The session couldn't be encrypted")?;
    document.extend(nonce);
    document.extend(contents);
    Ok(document)
}

pub fn unsealed(document: &[u8], key: &[u8; KEY_BYTES]) -> anyhow::Result<Vec<SavedFile>> {
    let (header, rest) = document
        .split_at_checked(HEADER_BYTES)
        .context("The encrypted session is incomplete")?;
    let (nonce, contents) = rest
        .split_at_checked(NONCE_LEN)
        .context("The encrypted session is incomplete")?;
    let mut contents = contents.to_vec();
    let contents = cipher(key)
        .open_in_place(
            Nonce::try_assume_unique_for_key(nonce)
                .ok()
                .context("The encrypted session is damaged")?,
            Aad::from(header),
            &mut contents,
        )
        .ok()
        .context("The encrypted session doesn't open with this computer's key")?;
    Ok(serde_json::from_slice(contents)?)
}

pub fn holds_a_sign_in(document: &[u8]) -> bool {
    document.starts_with(FORMAT) && document.get(FORMAT.len()) == Some(&SIGNED_IN)
}

fn cipher(key: &[u8; KEY_BYTES]) -> LessSafeKey {
    let key = UnboundKey::new(&CHACHA20_POLY1305, key).expect("the key has the cipher's length");
    LessSafeKey::new(key)
}

fn random_bytes<const LENGTH: usize>() -> anyhow::Result<[u8; LENGTH]> {
    let mut bytes = [0; LENGTH];
    SystemRandom::new()
        .fill(&mut bytes)
        .ok()
        .context("The system has no random numbers to offer")?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<SavedFile> {
        vec![SavedFile {
            user: "someone".to_owned(),
            name: "com.roblox.RobloxPlayer.cookies.tsv".to_owned(),
            contents: b"a secret".to_vec(),
        }]
    }

    #[test]
    fn only_the_same_key_opens_a_sealed_session() {
        let key = random_key().unwrap();
        let document = sealed(&files(), true, &key).unwrap();
        assert_eq!(unsealed(&document, &key).unwrap(), files());
        assert!(unsealed(&document, &random_key().unwrap()).is_err());
    }

    #[test]
    fn a_sealed_session_shows_nothing_but_whether_someone_is_signed_in() {
        let key = random_key().unwrap();
        let document = sealed(&files(), true, &key).unwrap();
        let leaked = document.windows(8).any(|bytes| bytes == b"a secret");
        assert!(!leaked);
        assert!(holds_a_sign_in(&document));
        assert!(!holds_a_sign_in(&sealed(&files(), false, &key).unwrap()));
    }

    #[test]
    fn a_changed_or_cut_session_is_refused() {
        let key = random_key().unwrap();
        let document = sealed(&files(), true, &key).unwrap();
        for position in [FORMAT.len(), HEADER_BYTES, document.len() - 1] {
            let mut changed = document.clone();
            changed[position] ^= 1;
            assert!(unsealed(&changed, &key).is_err());
        }
        assert!(unsealed(&document[..10], &key).is_err());
        assert!(unsealed(&document[..HEADER_BYTES + 4], &key).is_err());
    }
}
