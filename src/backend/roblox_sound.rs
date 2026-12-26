use anyhow::{Context, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::process::Command;

const PROGRAM: &str = "pactl";
const NAMES_OF_ROBLOX: [&str; 2] = ["roblox", "rosemary"];
const PROPERTIES_WITH_NAMES: [&str; 3] = [
    "application.name",
    "application.process.binary",
    "node.name",
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sound {
    pub volume_percent: Option<u32>,
    pub is_muted: bool,
    pub microphone_is_muted: Option<bool>,
}

#[derive(Clone, Copy)]
pub enum SoundChange {
    Volume(u32),
    Mute(bool),
    MuteMicrophone(bool),
}

#[derive(Deserialize)]
struct Stream {
    index: u32,
    #[serde(default)]
    mute: bool,
    #[serde(default)]
    volume: BTreeMap<String, Channel>,
    #[serde(default)]
    properties: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Channel {
    #[serde(default)]
    value_percent: String,
}

impl Stream {
    fn is_from_roblox(&self) -> bool {
        PROPERTIES_WITH_NAMES
            .iter()
            .filter_map(|property| self.properties.get(*property))
            .map(|name| name.to_lowercase())
            .any(|name| NAMES_OF_ROBLOX.iter().any(|roblox| name.contains(roblox)))
    }

    fn volume_percent(&self) -> Option<u32> {
        self.volume
            .values()
            .filter_map(|channel| channel.value_percent.trim_end_matches('%').parse().ok())
            .max()
    }
}

pub fn current() -> anyhow::Result<Sound> {
    let playing = streams("sink-inputs")?;
    let recording = streams("source-outputs")?;
    Ok(Sound {
        volume_percent: playing.iter().filter_map(Stream::volume_percent).max(),
        is_muted: !playing.is_empty() && playing.iter().all(|stream| stream.mute),
        microphone_is_muted: (!recording.is_empty())
            .then(|| recording.iter().all(|stream| stream.mute)),
    })
}

pub fn change(change: SoundChange) -> anyhow::Result<()> {
    let (listing, command, value) = match change {
        SoundChange::Volume(percent) => (
            "sink-inputs",
            "set-sink-input-volume",
            format!("{}%", percent.min(100)),
        ),
        SoundChange::Mute(mute) => (
            "sink-inputs",
            "set-sink-input-mute",
            u8::from(mute).to_string(),
        ),
        SoundChange::MuteMicrophone(mute) => (
            "source-outputs",
            "set-source-output-mute",
            u8::from(mute).to_string(),
        ),
    };
    for stream in streams(listing)? {
        run(&[command, &stream.index.to_string(), &value])?;
    }
    Ok(())
}

fn streams(listing: &str) -> anyhow::Result<Vec<Stream>> {
    let answer = run(&["--format=json", "list", listing])?;
    roblox_streams_in(&answer)
}

fn roblox_streams_in(answer: &str) -> anyhow::Result<Vec<Stream>> {
    let streams: Vec<Stream> =
        serde_json::from_str(answer).context("The list of playing programs couldn't be read")?;
    Ok(streams.into_iter().filter(Stream::is_from_roblox).collect())
}

fn run(arguments: &[&str]) -> anyhow::Result<String> {
    let output = Command::new(PROGRAM)
        .env("LC_ALL", "C.UTF-8")
        .args(arguments)
        .output()
        .context("Controlling the sound needs pactl")?;
    ensure!(
        output.status.success(),
        "pactl failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_roblox_is_changed_and_its_loudest_channel_is_shown() {
        let answer = r#"[
            {"index": 7, "mute": false, "volume": {"front-left": {"value": 1, "value_percent": "40%", "db": "x"}, "front-right": {"value_percent": "55%"}}, "properties": {"application.name": "RobloxPlayer"}},
            {"index": 8, "mute": true, "volume": {}, "properties": {"application.name": "Firefox", "application.process.binary": "firefox"}}
        ]"#;
        let streams = roblox_streams_in(answer).unwrap();
        assert_eq!(streams.len(), 1);
        assert_eq!(streams[0].index, 7);
        assert_eq!(streams[0].volume_percent(), Some(55));
    }
}
