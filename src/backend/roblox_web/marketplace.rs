use super::request::{escaped, get};
use super::thumbnails::{self, Thumbnail};
use serde::Deserialize;

const BUNDLE: &str = "Bundle";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub id: u64,
    pub is_bundle: bool,
    pub name: String,
    pub price: Option<u64>,
    pub picture_url: String,
}

impl Offer {
    pub fn page(&self) -> String {
        let kind = if self.is_bundle { "bundles" } else { "catalog" };
        format!("https://www.roblox.com/{kind}/{}", self.id)
    }
}

#[derive(Deserialize)]
struct Listing {
    data: Vec<ListedItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListedItem {
    id: u64,
    item_type: String,
    name: String,
    #[serde(default)]
    price: Option<u64>,
    #[serde(default)]
    lowest_price: Option<u64>,
}

pub fn search(text: &str) -> anyhow::Result<Vec<Offer>> {
    let mut path = "v1/search/items/details?Category=1&Limit=30&SalesTypeFilter=1".to_owned();
    if !text.is_empty() {
        path.push_str(&format!("&Keyword={}", escaped(text)));
    }
    let listing: Listing = get(None, "catalog", &path)?;
    let (bundles, assets): (Vec<&ListedItem>, Vec<&ListedItem>) = listing
        .data
        .iter()
        .partition(|item| item.item_type == BUNDLE);
    let ids = |items: Vec<&ListedItem>| items.iter().map(|item| item.id).collect::<Vec<_>>();
    let bundle_pictures = thumbnails::urls(Thumbnail::Bundle, &ids(bundles));
    let asset_pictures = thumbnails::urls(Thumbnail::Asset, &ids(assets));

    Ok(listing
        .data
        .into_iter()
        .map(|item| {
            let is_bundle = item.item_type == BUNDLE;
            let pictures = if is_bundle {
                &bundle_pictures
            } else {
                &asset_pictures
            };
            Offer {
                id: item.id,
                is_bundle,
                name: item.name,
                price: item.lowest_price.or(item.price),
                picture_url: pictures.get(&item.id).cloned().unwrap_or_default(),
            }
        })
        .collect())
}
