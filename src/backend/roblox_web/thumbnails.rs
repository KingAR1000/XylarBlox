use super::request::get;
use serde::Deserialize;
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

const MOST_IDS_AT_ONCE: usize = 100;
const TIME_TO_FINISH: Duration = Duration::from_millis(900);
const IS_READY: &str = "Completed";

#[derive(Clone, Copy)]
pub enum Thumbnail {
    Headshot,
    Avatar,
    LargeAvatar,
    Outfit,
    Asset,
    Bundle,
    GameIcon,
}

impl Thumbnail {
    fn path(self, ids: &str) -> String {
        match self {
            Self::Headshot => {
                format!("v1/users/avatar-headshot?userIds={ids}&size=150x150&format=Png")
            }
            Self::Avatar => format!("v1/users/avatar?userIds={ids}&size=250x250&format=Png"),
            Self::LargeAvatar => {
                format!("v1/users/avatar?userIds={ids}&size=720x720&format=Png")
            }
            Self::Outfit => {
                format!("v1/users/outfits?userOutfitIds={ids}&size=420x420&format=Png")
            }
            Self::Asset => format!("v1/assets?assetIds={ids}&size=420x420&format=Png"),
            Self::Bundle => {
                format!("v1/bundles/thumbnails?bundleIds={ids}&size=420x420&format=Png")
            }
            Self::GameIcon => format!("v1/games/icons?universeIds={ids}&size=256x256&format=Png"),
        }
    }
}

#[derive(Deserialize)]
struct Listing {
    data: Vec<Image>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Image {
    target_id: u64,
    state: String,
    image_url: Option<String>,
}

pub fn urls(kind: Thumbnail, ids: &[u64]) -> HashMap<u64, String> {
    let mut urls = finished_urls(kind, ids);
    let unfinished: Vec<u64> = ids
        .iter()
        .filter(|id| !urls.contains_key(id))
        .copied()
        .collect();
    if !unfinished.is_empty() {
        thread::sleep(TIME_TO_FINISH);
        urls.extend(finished_urls(kind, &unfinished));
    }
    urls
}

fn finished_urls(kind: Thumbnail, ids: &[u64]) -> HashMap<u64, String> {
    let mut urls = HashMap::new();
    for ids in ids.chunks(MOST_IDS_AT_ONCE) {
        let joined: Vec<String> = ids.iter().map(u64::to_string).collect();
        match get::<Listing>(None, "thumbnails", &kind.path(&joined.join(","))) {
            Ok(listing) => urls.extend(
                listing
                    .data
                    .into_iter()
                    .filter(|image| image.state == IS_READY)
                    .filter_map(|image| Some((image.target_id, image.image_url?))),
            ),
            Err(error) => eprintln!("Couldn't get pictures from Roblox: {error:#}"),
        }
    }
    urls
}
