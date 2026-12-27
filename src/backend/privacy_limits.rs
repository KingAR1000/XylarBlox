use super::rosemary_features;
use crate::state::{AppState, Client};
use std::path::Path;

const NAME_OF_ANY_MAC: &str = "Mac";

struct Limit {
    title: &'static str,
    variable: &'static str,
    value: &'static str,
}

const NO_MICROPHONE: Limit = Limit {
    title: "Block my microphone",
    variable: "ROSEMARY_MICROPHONE",
    value: "0",
};
const ANNOUNCED_MICROPHONE: Limit = Limit {
    title: "Tell me when the mic is on",
    variable: "ROSEMARY_MICROPHONE",
    value: "1",
};
const CLIPBOARD_ON_PASTE: Limit = Limit {
    title: "Keep my clipboard private",
    variable: "ROSEMARY_CLIPBOARD",
    value: "on-paste",
};
const NO_COMPUTER_NAME: Limit = Limit {
    title: "Hide my computer's name",
    variable: "ROSEMARY_HOST_NAME",
    value: NAME_OF_ANY_MAC,
};
const NO_LOCAL_NETWORK: Limit = Limit {
    title: "Keep Roblox off my home network",
    variable: "ROSEMARY_LOCAL_NETWORK",
    value: "0",
};

pub fn environment(state: &AppState, client: Client) -> Vec<(&'static str, String)> {
    chosen_in(state, client)
        .map(|limit| (limit.variable, limit.value.to_owned()))
        .collect()
}

pub fn ensure_enforceable(state: &AppState, client: Client, rosemary: &Path) -> anyhow::Result<()> {
    let ignored: Vec<&str> = chosen_in(state, client)
        .filter(|limit| !rosemary_features::understands(rosemary, limit.variable))
        .map(|limit| limit.title)
        .collect();
    anyhow::ensure!(
        ignored.is_empty(),
        "The selected Rosemary is too old for these privacy options, so Roblox wasn't started: {}. Update Rosemary, or turn them off in Settings.",
        ignored.join(", ")
    );
    Ok(())
}

fn chosen_in(state: &AppState, client: Client) -> impl Iterator<Item = Limit> {
    [
        (state.block_microphone(), NO_MICROPHONE),
        (
            state.notify_microphone() && !state.block_microphone(),
            ANNOUNCED_MICROPHONE,
        ),
        (
            state.private_clipboard() && client == Client::Player,
            CLIPBOARD_ON_PASTE,
        ),
        (state.hide_computer_name(), NO_COMPUTER_NAME),
        (state.block_local_network(), NO_LOCAL_NETWORK),
    ]
    .into_iter()
    .filter_map(|(is_chosen, limit)| is_chosen.then_some(limit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::glib;

    #[test]
    fn only_chosen_limits_reach_rosemary() {
        let state: AppState = glib::Object::new();
        assert!(environment(&state, Client::Player).is_empty());

        state.set_block_microphone(true);
        state.set_private_clipboard(true);
        assert_eq!(environment(&state, Client::Player).len(), 2);
        assert_eq!(
            environment(&state, Client::Studio),
            [("ROSEMARY_MICROPHONE", "0".to_owned())]
        );
    }

    #[test]
    fn a_rosemary_that_would_ignore_a_limit_is_refused() {
        let rosemary = std::env::temp_dir().join(format!("xylarblox-old-{}", std::process::id()));
        std::fs::write(&rosemary, "knows ROSEMARY_MICROPHONE only").unwrap();
        let state: AppState = glib::Object::new();
        state.set_block_microphone(true);
        assert!(ensure_enforceable(&state, Client::Player, &rosemary).is_ok());

        state.set_block_local_network(true);
        let refusal = ensure_enforceable(&state, Client::Player, &rosemary).unwrap_err();
        assert!(refusal.to_string().contains(NO_LOCAL_NETWORK.title));
        std::fs::remove_file(&rosemary).unwrap();
    }
}
