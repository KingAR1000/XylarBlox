use crate::backend::background::{Cancelled, Progress};
use crate::backend::roblox::{forget_confirmation, remember_confirmation, was_confirmed_recently};
use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::thread::JoinHandle;

#[derive(Serialize, Deserialize)]
struct Installed {
    version: String,
}

pub trait Release: Send + 'static {
    fn version(&self) -> &str;
}

pub struct Component<R> {
    pub name: &'static str,
    pub record: std::path::PathBuf,
    pub is_complete: fn() -> bool,
    pub newest: fn() -> anyhow::Result<R>,
    pub install: fn(&R, &Progress) -> anyhow::Result<()>,
}

pub struct UpdateCheck<R> {
    component: Component<R>,
    installed: Option<String>,
    asked: Option<JoinHandle<anyhow::Result<R>>>,
}

pub fn recorded_version(record: &Path) -> Option<String> {
    let installed: Installed = toml::from_str(&fs::read_to_string(record).ok()?).ok()?;
    Some(installed.version)
}

impl<R: Release> Component<R> {
    pub fn installed_version(&self) -> Option<String> {
        (self.is_complete)()
            .then(|| recorded_version(&self.record))
            .flatten()
    }

    pub fn has_update(&self) -> anyhow::Result<bool> {
        let newest = (self.newest)()?;
        let is_newest = self.installed_version().as_deref() == Some(newest.version());
        if is_newest {
            remember_confirmation(&self.record);
        } else {
            forget_confirmation(&self.record);
        }
        Ok(!is_newest)
    }

    pub fn start_update_check(self) -> UpdateCheck<R> {
        let installed = self.installed_version();
        let is_fresh = installed.is_some() && was_confirmed_recently(&self.record);
        UpdateCheck {
            asked: (!is_fresh).then(|| std::thread::spawn(self.newest)),
            component: self,
            installed,
        }
    }
}

impl<R: Release> UpdateCheck<R> {
    pub fn finish(self, progress: &Progress) -> anyhow::Result<()> {
        let Some(asked) = self.asked else {
            return Ok(());
        };
        let name = self.component.name;
        let updated = asked
            .join()
            .unwrap_or_else(|_| Err(anyhow!("The update check stopped unexpectedly.")))
            .and_then(|newest| {
                self.component
                    .bring_to(&newest, self.installed.as_deref(), progress)
            });
        match updated {
            Err(error) if self.installed.is_some() && !error.is::<Cancelled>() => {
                eprintln!("Starting the installed {name} without updating: {error:#}");
                Ok(())
            }
            updated => updated,
        }
    }
}

impl<R: Release> Component<R> {
    pub(super) fn bring_to(
        &self,
        newest: &R,
        installed: Option<&str>,
        progress: &Progress,
    ) -> anyhow::Result<()> {
        if installed == Some(newest.version()) {
            remember_confirmation(&self.record);
            return Ok(());
        }
        (self.install)(newest, progress)?;
        fs::write(
            &self.record,
            toml::to_string(&Installed {
                version: newest.version().to_owned(),
            })?,
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Newest(&'static str);

    impl Release for Newest {
        fn version(&self) -> &str {
            self.0
        }
    }

    #[test]
    fn a_found_update_is_installed_even_right_after_another_check() {
        let record =
            std::env::temp_dir().join(format!("xylarblox-update-{}.toml", std::process::id()));
        fs::write(&record, "version = \"1\"").unwrap();
        let component = |newest: fn() -> anyhow::Result<Newest>| Component {
            name: "test",
            record: record.clone(),
            is_complete: || true,
            newest,
            install: |_, _| Ok(()),
        };
        assert!(!component(|| Ok(Newest("1"))).has_update().unwrap());
        assert!(was_confirmed_recently(&record));
        assert!(component(|| Ok(Newest("2"))).has_update().unwrap());
        assert!(!was_confirmed_recently(&record));
        assert!(component(|| Err(anyhow!("offline"))).has_update().is_err());
        fs::remove_file(record).unwrap();
    }
}
