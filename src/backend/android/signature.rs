use anyhow::{Context, bail, ensure};
use ring::signature::{
    RSA_PKCS1_1024_8192_SHA256_FOR_LEGACY_USE_ONLY as RSA_PKCS1_ROBLOX_KEY_SIZE, UnparsedPublicKey,
};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const ROBLOX_CERTIFICATE_SHA256: &str =
    "44932ea35a17a267372d71b54d1a0cb3da0dca5113e94406ae2fe18090ba1477";

const END_OF_CENTRAL_DIRECTORY: &[u8] = b"PK\x05\x06";
const END_RECORD_SIZE: u64 = 22;
const CENTRAL_DIRECTORY_OFFSET: usize = 16;
const SIGNING_BLOCK_MAGIC: &[u8] = b"APK Sig Block 42";
const SIGNING_BLOCK_FOOTER_SIZE: u64 = 24;
const LONGEST_SIGNING_BLOCK: u64 = 16 * 1024 * 1024;
const LONGEST_CENTRAL_DIRECTORY: u64 = 64 * 1024 * 1024;
const SCHEME_V2: u32 = 0x7109_871a;
const SCHEME_V3: u32 = 0xf053_68c0;
const RSA_PKCS1_SHA256: u32 = 0x0103;
const CHUNK_SIZE: usize = 1 << 20;
const CHUNK_MARK: u8 = 0xa5;
const ALL_CHUNKS_MARK: u8 = 0x5a;

const DER_SEQUENCE: u8 = 0x30;
const DER_BIT_STRING: u8 = 0x03;
const DER_VERSION: u8 = 0xa0;
const FIELDS_BEFORE_PUBLIC_KEY: usize = 5;

pub fn ensure_signed_by_roblox(apk: &Path) -> anyhow::Result<()> {
    ensure_signed_by(&mut File::open(apk)?, ROBLOX_CERTIFICATE_SHA256)
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> anyhow::Result<&'a [u8]> {
        let (taken, rest) = self
            .0
            .split_at_checked(length)
            .context("The signature is cut short")?;
        self.0 = rest;
        Ok(taken)
    }

    fn number(&mut self) -> anyhow::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }

    fn prefixed(&mut self) -> anyhow::Result<Reader<'a>> {
        let length = self.number()? as usize;
        Ok(Reader(self.take(length)?))
    }

    fn der(&mut self) -> anyhow::Result<(u8, Reader<'a>)> {
        let [tag, first] = *self.take(2)? else {
            bail!("The certificate is cut short")
        };
        let length = match first {
            0..=0x7f => first as usize,
            0x81..=0x84 => self
                .take(first as usize - 0x80)?
                .iter()
                .fold(0, |length, byte| (length << 8) | *byte as usize),
            _ => bail!("The certificate has an unsupported length"),
        };
        Ok((tag, Reader(self.take(length)?)))
    }

    fn der_expecting(&mut self, wanted: u8) -> anyhow::Result<Reader<'a>> {
        let (tag, content) = self.der()?;
        ensure!(tag == wanted, "The certificate has an unexpected layout");
        Ok(content)
    }
}

struct Sections {
    entries_size: u64,
    signing_block: Vec<u8>,
    central_directory: Vec<u8>,
    end_record: Vec<u8>,
}

fn bytes_at(file: &mut (impl Read + Seek), start: u64, size: u64) -> anyhow::Result<Vec<u8>> {
    let mut bytes = vec![0; usize::try_from(size)?];
    file.seek(SeekFrom::Start(start))?;
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn sections(apk: &mut (impl Read + Seek)) -> anyhow::Result<Sections> {
    let size = apk.seek(SeekFrom::End(0))?;
    let end = size
        .checked_sub(END_RECORD_SIZE)
        .context("The file is too small to be an APK")?;
    let end_record = bytes_at(apk, end, END_RECORD_SIZE)?;
    ensure!(
        end_record.starts_with(END_OF_CENTRAL_DIRECTORY),
        "The file is not a complete APK"
    );
    let offset = &end_record[CENTRAL_DIRECTORY_OFFSET..CENTRAL_DIRECTORY_OFFSET + 4];
    let directory = u64::from(u32::from_le_bytes(offset.try_into()?));
    ensure!(
        directory <= end && end - directory <= LONGEST_CENTRAL_DIRECTORY,
        "The APK has no file list"
    );
    let footer_start = directory
        .checked_sub(SIGNING_BLOCK_FOOTER_SIZE)
        .context("The APK is not signed")?;
    let footer = bytes_at(apk, footer_start, SIGNING_BLOCK_FOOTER_SIZE)?;
    ensure!(footer[8..] == *SIGNING_BLOCK_MAGIC, "The APK is not signed");
    let block_size = u64::from_le_bytes(footer[..8].try_into()?);
    let start = block_size
        .checked_add(8)
        .filter(|&whole| whole <= LONGEST_SIGNING_BLOCK)
        .and_then(|whole| directory.checked_sub(whole))
        .filter(|start| start + 8 <= footer_start)
        .context("The APK's signature is damaged")?;
    ensure!(
        bytes_at(apk, start, 8)? == footer[..8],
        "The APK's signature is damaged"
    );
    Ok(Sections {
        entries_size: start,
        signing_block: bytes_at(apk, start + 8, footer_start - start - 8)?,
        central_directory: bytes_at(apk, directory, end - directory)?,
        end_record,
    })
}

fn signer(signing_block: &[u8]) -> anyhow::Result<(u32, Reader<'_>)> {
    let mut blocks = Reader(signing_block);
    let mut found = None;
    while !blocks.0.is_empty() {
        let length = usize::try_from(u64::from_le_bytes(blocks.take(8)?.try_into()?))?;
        let mut block = Reader(blocks.take(length)?);
        let scheme = block.number()?;
        if scheme == SCHEME_V2 || (scheme == SCHEME_V3 && found.is_none()) {
            found = Some((scheme, block));
        }
    }
    let (scheme, mut block) = found.context("The APK has no supported signature")?;
    let mut signers = block.prefixed()?;
    let signer = signers.prefixed()?;
    ensure!(block.0.is_empty(), "The APK's signature is damaged");
    ensure!(signers.0.is_empty(), "The APK has more than one signer");
    Ok((scheme, signer))
}

struct PublicKey<'a> {
    encoded: &'a [u8],
    rsa: &'a [u8],
}

fn public_key(certificate: &[u8]) -> anyhow::Result<PublicKey<'_>> {
    let mut details = Reader(certificate)
        .der_expecting(DER_SEQUENCE)?
        .der_expecting(DER_SEQUENCE)?;
    if details.0.first() == Some(&DER_VERSION) {
        details.der()?;
    }
    for _ in 0..FIELDS_BEFORE_PUBLIC_KEY {
        details.der()?;
    }
    let from_key = details.0;
    let mut key = details.der_expecting(DER_SEQUENCE)?;
    let encoded = &from_key[..from_key.len() - details.0.len()];
    key.der_expecting(DER_SEQUENCE)?;
    let bits = key.der_expecting(DER_BIT_STRING)?.0;
    Ok(PublicKey {
        encoded,
        rsa: bits
            .strip_prefix(&[0])
            .context("The certificate's key is damaged")?,
    })
}

fn digest_of_chunk(chunk: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update([CHUNK_MARK])
        .chain_update((chunk.len() as u32).to_le_bytes())
        .chain_update(chunk)
        .finalize()
        .into()
}

fn content_digest(apk: &mut (impl Read + Seek), sections: &Sections) -> anyhow::Result<[u8; 32]> {
    let mut digests = Vec::new();
    let mut chunk = vec![0; CHUNK_SIZE];
    let mut left = sections.entries_size;
    apk.seek(SeekFrom::Start(0))?;
    while left > 0 {
        let size = left.min(CHUNK_SIZE as u64) as usize;
        apk.read_exact(&mut chunk[..size])?;
        digests.extend(digest_of_chunk(&chunk[..size]));
        left -= size as u64;
    }

    let mut end_record = sections.end_record.clone();
    end_record[CENTRAL_DIRECTORY_OFFSET..CENTRAL_DIRECTORY_OFFSET + 4]
        .copy_from_slice(&u32::try_from(sections.entries_size)?.to_le_bytes());
    for part in [&sections.central_directory, &end_record] {
        for chunk in part.chunks(CHUNK_SIZE) {
            digests.extend(digest_of_chunk(chunk));
        }
    }
    let count = (digests.len() / 32) as u32;
    Ok(Sha256::new()
        .chain_update([ALL_CHUNKS_MARK])
        .chain_update(count.to_le_bytes())
        .chain_update(digests)
        .finalize()
        .into())
}

fn ensure_signed_by(apk: &mut (impl Read + Seek), certificate_sha256: &str) -> anyhow::Result<()> {
    let sections = sections(apk)?;
    let (scheme, mut signer) = signer(&sections.signing_block)?;
    let signed = signer.prefixed()?.0;
    if scheme == SCHEME_V3 {
        signer.take(8)?;
    }
    let mut signatures = signer.prefixed()?;

    let mut signed_fields = Reader(signed);
    let mut digests = signed_fields.prefixed()?;
    let certificate = signed_fields.prefixed()?.prefixed()?.0;
    let fingerprint: String = Sha256::digest(certificate)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    ensure!(
        fingerprint == certificate_sha256,
        "The APK is not signed by Roblox"
    );
    let key = public_key(certificate)?;
    ensure!(
        signer.prefixed()?.0 == key.encoded && signer.0.is_empty(),
        "The APK's signature names another key"
    );

    let mut is_verified = false;
    while !is_verified && !signatures.0.is_empty() {
        let mut signature = signatures.prefixed()?;
        if signature.number()? == RSA_PKCS1_SHA256 {
            UnparsedPublicKey::new(&RSA_PKCS1_ROBLOX_KEY_SIZE, key.rsa)
                .verify(signed, signature.prefixed()?.0)
                .ok()
                .context("The APK's signature is wrong")?;
            is_verified = true;
        }
    }
    ensure!(
        is_verified,
        "The APK's signature uses an unsupported algorithm"
    );
    while !digests.0.is_empty() {
        let mut digest = digests.prefixed()?;
        if digest.number()? == RSA_PKCS1_SHA256 {
            ensure!(
                digest.prefixed()?.0 == content_digest(apk, &sections)?,
                "The APK was changed after Roblox signed it"
            );
            return Ok(());
        }
    }
    bail!("The APK's signature does not cover its content")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const SIGNED: &[u8] = include_bytes!("testdata/signed.apk");
    const SIGNED_BY: &str = include_str!("testdata/certificate.sha256");

    #[test]
    fn an_untouched_apk_from_the_expected_signer_is_accepted() {
        ensure_signed_by(&mut Cursor::new(SIGNED), SIGNED_BY.trim()).unwrap();
    }

    #[test]
    fn another_signer_is_refused() {
        let refusal =
            ensure_signed_by(&mut Cursor::new(SIGNED), ROBLOX_CERTIFICATE_SHA256).unwrap_err();
        assert!(refusal.to_string().contains("not signed by Roblox"));
    }

    #[test]
    fn no_changed_or_missing_byte_is_accepted() {
        for at in 0..SIGNED.len() {
            let mut changed = SIGNED.to_vec();
            changed[at] ^= 1;
            assert!(
                ensure_signed_by(&mut Cursor::new(&changed), SIGNED_BY.trim()).is_err(),
                "byte {at}"
            );
            assert!(
                ensure_signed_by(&mut Cursor::new(&SIGNED[..at]), SIGNED_BY.trim()).is_err(),
                "length {at}"
            );
        }
    }
}
