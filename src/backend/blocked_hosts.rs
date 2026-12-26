use crate::state::AppState;

const TELEMETRY: [&str; 13] = [
    "client-telemetry.roblox.com",
    "ephemeralcounters.api.roblox.com",
    "metrics.roblox.com",
    "tracing.roblox.com",
    "ncs.roblox.com",
    "gold.roblox.com",
    "silver.roblox.com",
    "pulsar.roblox.com",
    "abtesting.roblox.com",
    "upload.crashes.roblox.com",
    "upload.crashes.rbxinfra.com",
    "uploads.backtrace.rbx.com",
    "sentry-relay.rbxinfra.com",
];
const VOICE_CHAT: [&str; 1] = ["voice.roblox.com"];

pub const BLOCK_HOST_VARIABLE: &str = "ROSEMARY_BLOCK_HOST";

pub fn chosen_in(state: &AppState) -> Option<String> {
    let mut hosts = Vec::new();
    if state.block_telemetry() {
        hosts.extend(TELEMETRY.map(str::to_owned));
    }
    if state.block_voice_chat() {
        hosts.extend(VOICE_CHAT.map(str::to_owned));
    }
    hosts.extend(hosts_in(&state.blocked_hosts()));
    (!hosts.is_empty()).then(|| hosts.join(","))
}

pub fn hosts_in(text: &str) -> Vec<String> {
    let mut hosts = Vec::new();
    for word in text.split(|character: char| character == ',' || character.is_whitespace()) {
        if let Some(host) = host_in(word)
            && !hosts.contains(&host)
        {
            hosts.push(host);
        }
    }
    hosts
}

fn host_in(word: &str) -> Option<String> {
    let after_scheme = word.split_once("://").map_or(word, |(_, rest)| rest);
    let host = after_scheme
        .split(['/', ':', '?', '#'])
        .next()?
        .trim_matches('.')
        .to_ascii_lowercase();
    let is_valid = host.contains('.')
        && host
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || ".-".contains(character));
    is_valid.then_some(host)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::glib;

    #[test]
    fn nothing_is_blocked_unless_chosen() {
        let state: AppState = glib::Object::new();
        assert_eq!(chosen_in(&state), None);

        state.set_block_voice_chat(true);
        assert_eq!(chosen_in(&state).as_deref(), Some("voice.roblox.com"));

        state.set_block_telemetry(true);
        state.set_blocked_hosts("ads.example.com");
        let hosts = chosen_in(&state).unwrap();
        assert_eq!(
            hosts.split(',').count(),
            TELEMETRY.len() + VOICE_CHAT.len() + 1
        );
        assert!(!hosts.contains(' '));
    }

    #[test]
    fn pasted_addresses_become_plain_host_names() {
        assert_eq!(
            hosts_in(
                "https://Ads.Example.com/path?x=1, tracker.net:443  nonsense a_b.com tracker.net"
            ),
            ["ads.example.com", "tracker.net"]
        );
    }
}
