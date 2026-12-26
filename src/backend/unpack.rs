use anyhow::Context;
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use zip::ZipArchive;

const MOST_WORKERS: usize = 4;
const PERMISSION_BITS: u32 = 0o777;

struct PlannedFile {
    index: usize,
    size: u64,
    path: PathBuf,
}

#[derive(Default)]
struct Plan {
    directories: BTreeSet<PathBuf>,
    directory_modes: Vec<(PathBuf, u32)>,
    files: Vec<PlannedFile>,
}

pub fn unpack_zip(archive: &Path, destination: &Path) -> anyhow::Result<()> {
    let mut zip = ZipArchive::new(File::open(archive)?)?;
    let Some(plan) = plan_for_parallel_unpacking(&mut zip, destination)? else {
        return Ok(zip.extract(destination)?);
    };
    drop(zip);

    fs::create_dir_all(destination)?;
    for directory in &plan.directories {
        fs::create_dir_all(directory)?;
    }
    write_files(archive, &plan.files)?;
    for (directory, mode) in plan.directory_modes.iter().rev() {
        fs::set_permissions(directory, fs::Permissions::from_mode(*mode))?;
    }
    Ok(())
}

fn plan_for_parallel_unpacking(
    zip: &mut ZipArchive<File>,
    destination: &Path,
) -> anyhow::Result<Option<Plan>> {
    let mut plan = Plan::default();
    let mut file_paths = BTreeSet::new();

    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        let Some(name) = entry.enclosed_name().filter(|_| !entry.is_symlink()) else {
            return Ok(None);
        };
        let path = destination.join(name);
        if entry.is_dir() {
            if let Some(mode) = entry.unix_mode() {
                plan.directory_modes
                    .push((path.clone(), mode & PERMISSION_BITS));
            }
            plan.directories.insert(path);
            continue;
        }
        if let Some(parent) = path.parent() {
            plan.directories.insert(parent.to_owned());
        }
        if !file_paths.insert(path.clone()) {
            return Ok(None);
        }
        plan.files.push(PlannedFile {
            index,
            size: entry.size(),
            path,
        });
    }

    plan.directory_modes.sort();
    plan.files.sort_by_key(|file| std::cmp::Reverse(file.size));
    Ok(Some(plan))
}

fn write_files(archive: &Path, files: &[PlannedFile]) -> anyhow::Result<()> {
    let workers = std::thread::available_parallelism()
        .map_or(1, |cores| cores.get())
        .min(MOST_WORKERS);
    let next_file = AtomicUsize::new(0);

    std::thread::scope(|scope| {
        let running: Vec<_> = (0..workers)
            .map(|_| scope.spawn(|| write_remaining_files(archive, files, &next_file)))
            .collect();
        running.into_iter().try_for_each(|worker| {
            worker
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Unpacking stopped unexpectedly.")))
        })
    })
}

fn write_remaining_files(
    archive: &Path,
    files: &[PlannedFile],
    next_file: &AtomicUsize,
) -> anyhow::Result<()> {
    let mut zip = ZipArchive::new(File::open(archive)?)?;
    while let Some(file) = files.get(next_file.fetch_add(1, Ordering::Relaxed)) {
        let written = write_file(&mut zip, file)
            .with_context(|| format!("Extracting {} failed", file.path.display()));
        if written.is_err() {
            next_file.store(files.len(), Ordering::Relaxed);
            return written;
        }
    }
    Ok(())
}

fn write_file(zip: &mut ZipArchive<File>, file: &PlannedFile) -> anyhow::Result<()> {
    let mut entry = zip.by_index(file.index)?;
    let mut unpacked = File::create_new(&file.path)?;
    io::copy(&mut entry, &mut unpacked)?;
    if let Some(mode) = entry.unix_mode() {
        unpacked.set_permissions(fs::Permissions::from_mode(mode & PERMISSION_BITS))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("xylarblox-unpack-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn archive(&self, fill: impl FnOnce(&mut ZipWriter<File>)) -> PathBuf {
            let path = self.0.join("archive.zip");
            let mut zip = ZipWriter::new(File::create(&path).unwrap());
            fill(&mut zip);
            zip.finish().unwrap();
            path
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn mode_of(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & PERMISSION_BITS
    }

    fn with_mode(mode: u32) -> SimpleFileOptions {
        SimpleFileOptions::default().unix_permissions(mode)
    }

    fn fill_with_an_app(zip: &mut ZipWriter<File>) {
        zip.add_directory("App/Read only", with_mode(0o555))
            .unwrap();
        zip.start_file("App/Read only/inside", with_mode(0o644))
            .unwrap();
        zip.write_all(b"inside").unwrap();
        zip.start_file("App/MacOS/run", with_mode(0o755)).unwrap();
        zip.write_all(&[7; 300_000]).unwrap();
        for index in 0..100 {
            zip.start_file(format!("App/content/{index}"), with_mode(0o600))
                .unwrap();
            write!(zip, "file {index}").unwrap();
        }
    }

    #[test]
    fn unpacks_every_file_like_the_zip_crate_does() {
        let sandbox = Sandbox::new("same");
        let archive = sandbox.archive(fill_with_an_app);
        let (ours, reference) = (sandbox.0.join("ours"), sandbox.0.join("reference"));
        unpack_zip(&archive, &ours).unwrap();
        ZipArchive::new(File::open(&archive).unwrap())
            .unwrap()
            .extract(&reference)
            .unwrap();

        let relative_files = |root: &Path| -> Vec<PathBuf> {
            crate::utils::files_under(root)
                .unwrap()
                .iter()
                .map(|file| file.strip_prefix(root).unwrap().to_owned())
                .collect()
        };
        let files = relative_files(&ours);
        assert_eq!(files.len(), 102);
        assert_eq!(files, relative_files(&reference));
        for path in files
            .iter()
            .map(PathBuf::as_path)
            .chain([Path::new("App/Read only"), Path::new("App/MacOS")])
        {
            let (ours, reference) = (ours.join(path), reference.join(path));
            assert_eq!(mode_of(&ours), mode_of(&reference), "{}", path.display());
            if ours.is_file() {
                assert_eq!(fs::read(ours).unwrap(), fs::read(reference).unwrap());
            }
        }

        for root in [ours, reference] {
            fs::set_permissions(
                root.join("App/Read only"),
                fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
    }

    #[test]
    fn archives_with_symlinks_keep_their_links() {
        let sandbox = Sandbox::new("links");
        let archive = sandbox.archive(|zip| {
            zip.start_file("App/real", with_mode(0o644)).unwrap();
            zip.write_all(b"real").unwrap();
            zip.add_symlink("App/link", "real", with_mode(0o777))
                .unwrap();
        });
        let destination = sandbox.0.join("out");
        unpack_zip(&archive, &destination).unwrap();
        assert_eq!(
            fs::read_link(destination.join("App/link")).unwrap(),
            Path::new("real")
        );
    }

    #[test]
    fn escaping_and_damaged_archives_are_refused() {
        let sandbox = Sandbox::new("refused");
        let escaping = sandbox.archive(|zip| {
            zip.start_file("../escaped", with_mode(0o644)).unwrap();
            zip.write_all(b"escaped").unwrap();
        });
        assert!(unpack_zip(&escaping, &sandbox.0.join("out")).is_err());
        assert!(!sandbox.0.join("escaped").exists());

        let damaged = sandbox.archive(fill_with_an_app);
        let mut contents = fs::read(&damaged).unwrap();
        let payload = contents
            .windows(4)
            .position(|bytes| bytes == b"file")
            .unwrap_or(200);
        contents[payload..payload + 4].copy_from_slice(b"\xff\xff\xff\xff");
        fs::write(&damaged, contents).unwrap();
        assert!(unpack_zip(&damaged, &sandbox.0.join("damaged")).is_err());
    }
}
