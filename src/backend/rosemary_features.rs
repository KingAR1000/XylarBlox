use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

const SCAN_CHUNK_SIZE: usize = 8 << 20;

static SCANNED_BINARIES: Mutex<BTreeMap<(PathBuf, &'static str), ScannedBinary>> =
    Mutex::new(BTreeMap::new());

struct ScannedBinary {
    modified: SystemTime,
    size: u64,
    understands: bool,
}

pub fn understands(rosemary: &Path, variable: &'static str) -> bool {
    let real_runtime = rosemary
        .canonicalize()
        .ok()
        .and_then(|program| Some(program.parent()?.parent()?.join("libexec").join("rosemary")));
    [Some(rosemary.to_owned()), real_runtime]
        .into_iter()
        .flatten()
        .any(|binary| binary_mentions(&binary, variable))
}

fn binary_mentions(binary: &Path, variable: &'static str) -> bool {
    let Ok(metadata) = binary.metadata() else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let mut scanned = SCANNED_BINARIES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let key = (binary.to_owned(), variable);

    if let Some(earlier_scan) = scanned.get(&key)
        && earlier_scan.modified == modified
        && earlier_scan.size == metadata.len()
    {
        return earlier_scan.understands;
    }

    let understands = contains(binary, variable.as_bytes());
    scanned.insert(
        key,
        ScannedBinary {
            modified,
            size: metadata.len(),
            understands,
        },
    );
    understands
}

fn contains(path: &Path, marker: &[u8]) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut chunk = vec![0; SCAN_CHUNK_SIZE];
    let mut end_of_previous_chunk = Vec::new();

    loop {
        let read_size = match file.read(&mut chunk) {
            Ok(0) | Err(_) => return false,
            Ok(read_size) => read_size,
        };
        let mut searched = std::mem::take(&mut end_of_previous_chunk);
        searched.extend_from_slice(&chunk[..read_size]);
        if searched
            .windows(marker.len())
            .any(|window| window == marker)
        {
            return true;
        }
        let kept_from = searched.len().saturating_sub(marker.len() - 1);
        end_of_previous_chunk = searched[kept_from..].to_vec();
    }
}
