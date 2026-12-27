use super::req_agent::api_agent;
use super::{game_details, paths};
use anyhow::{Context, ensure};
use std::fs;

const LARGEST_ICON: u64 = 4 * 1024 * 1024;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

pub fn save(place_id: u64) -> anyhow::Result<()> {
    let url = game_details::fetch(place_id)?
        .icon_url
        .context("The game has no icon yet")?;
    let icon = api_agent()
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(LARGEST_ICON)
        .read_to_vec()?;
    ensure!(
        icon.starts_with(PNG_SIGNATURE),
        "The game's icon isn't a PNG"
    );
    let file = paths::game_icon_file(place_id);
    if let Some(directory) = file.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&file, icon).with_context(|| format!("Couldn't save {}", file.display()))
}
