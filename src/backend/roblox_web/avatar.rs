use super::Session;
use super::request::{get, post};
use super::thumbnails::{self, Thumbnail};
use anyhow::ensure;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub picture_url: String,
    pub worn_as: Option<Value>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Wearing,
    Outfits,
    Hair,
    Hats,
    Face,
    Tops,
    Bottoms,
    Shoes,
    Accessories,
    Body,
}

impl Category {
    pub const ALL: [Self; 10] = [
        Self::Wearing,
        Self::Outfits,
        Self::Hair,
        Self::Hats,
        Self::Face,
        Self::Tops,
        Self::Bottoms,
        Self::Shoes,
        Self::Accessories,
        Self::Body,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wearing => "Wearing",
            Self::Outfits => "Outfits",
            Self::Hair => "Hair",
            Self::Hats => "Hats",
            Self::Face => "Face",
            Self::Tops => "Tops",
            Self::Bottoms => "Bottoms",
            Self::Shoes => "Shoes",
            Self::Accessories => "Accessories",
            Self::Body => "Body",
        }
    }

    fn asset_types(self) -> &'static [(&'static str, u64)] {
        match self {
            Self::Wearing | Self::Outfits => &[],
            Self::Hair => &[("HairAccessory", 41)],
            Self::Hats => &[("Hat", 8)],
            Self::Face => &[
                ("Face", 18),
                ("FaceAccessory", 42),
                ("EyebrowAccessory", 76),
                ("EyelashAccessory", 77),
            ],
            Self::Tops => &[
                ("Shirt", 11),
                ("TShirt", 2),
                ("TShirtAccessory", 64),
                ("ShirtAccessory", 65),
                ("JacketAccessory", 67),
                ("SweaterAccessory", 68),
            ],
            Self::Bottoms => &[
                ("Pants", 12),
                ("PantsAccessory", 66),
                ("ShortsAccessory", 69),
                ("DressSkirtAccessory", 72),
            ],
            Self::Shoes => &[("LeftShoeAccessory", 70), ("RightShoeAccessory", 71)],
            Self::Accessories => &[
                ("NeckAccessory", 43),
                ("ShoulderAccessory", 44),
                ("FrontAccessory", 45),
                ("BackAccessory", 46),
                ("WaistAccessory", 47),
            ],
            Self::Body => &[
                ("Head", 17),
                ("DynamicHead", 79),
                ("Torso", 27),
                ("RightArm", 28),
                ("LeftArm", 29),
                ("LeftLeg", 30),
                ("RightLeg", 31),
            ],
        }
    }
}

#[derive(Deserialize)]
struct Avatar {
    assets: Vec<Value>,
}

#[derive(Deserialize)]
struct Listing<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
struct Outfit {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnedAsset {
    asset_id: u64,
    name: String,
    asset_type: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChangeResult {
    success: bool,
    #[serde(default)]
    invalid_asset_ids: Vec<u64>,
}

pub fn wearing(user_id: u64) -> anyhow::Result<Vec<Item>> {
    let avatar: Avatar = get(None, "avatar", &format!("v1/users/{user_id}/avatar"))?;
    let items = avatar
        .assets
        .into_iter()
        .filter_map(|asset| {
            Some(Item {
                id: asset["id"].as_u64()?,
                name: asset["name"].as_str()?.to_owned(),
                picture_url: String::new(),
                worn_as: Some(asset),
            })
        })
        .collect();
    Ok(with_pictures(items, Thumbnail::Asset))
}

pub fn owned(session: &Session, user_id: u64, category: Category) -> anyhow::Result<Vec<Item>> {
    match category {
        Category::Wearing => wearing(user_id),
        Category::Outfits => outfits(session, user_id),
        _ => assets(session, user_id, category),
    }
}

fn outfits(session: &Session, user_id: u64) -> anyhow::Result<Vec<Item>> {
    let outfits: Listing<Outfit> = get(
        Some(session),
        "avatar",
        &format!("v2/avatar/users/{user_id}/outfits?page=1&itemsPerPage=50&isEditable=true"),
    )?;
    let items = outfits
        .data
        .into_iter()
        .map(|outfit| Item {
            id: outfit.id,
            name: outfit.name,
            picture_url: String::new(),
            worn_as: None,
        })
        .collect();
    Ok(with_pictures(items, Thumbnail::Outfit))
}

fn assets(session: &Session, user_id: u64, category: Category) -> anyhow::Result<Vec<Item>> {
    let types = category.asset_types();
    let names: Vec<&str> = types.iter().map(|(name, _)| *name).collect();
    let owned: Listing<OwnedAsset> = get(
        Some(session),
        "inventory",
        &format!(
            "v2/users/{user_id}/inventory?assetTypes={}&limit=100&sortOrder=Desc",
            names.join(",")
        ),
    )?;
    let items = owned
        .data
        .into_iter()
        .filter_map(|asset| {
            let (type_name, type_id) = types.iter().find(|(name, _)| *name == asset.asset_type)?;
            Some(Item {
                id: asset.asset_id,
                worn_as: Some(json!({
                    "id": asset.asset_id,
                    "name": asset.name,
                    "assetType": { "id": type_id, "name": type_name },
                })),
                name: asset.name,
                picture_url: String::new(),
            })
        })
        .collect();
    Ok(with_pictures(items, Thumbnail::Asset))
}

pub fn wear(session: &Session, items: &[Item]) -> anyhow::Result<()> {
    let assets: Vec<&Value> = items
        .iter()
        .filter_map(|item| item.worn_as.as_ref())
        .collect();
    let result: ChangeResult = post(
        Some(session),
        "avatar",
        "v2/avatar/set-wearing-assets",
        &json!({ "assets": assets }),
    )?;
    ensure!(
        result.success && result.invalid_asset_ids.is_empty(),
        "Roblox didn't accept this combination of items."
    );
    Ok(())
}

pub fn wear_outfit(session: &Session, outfit_id: u64) -> anyhow::Result<()> {
    let result: ChangeResult = post(
        Some(session),
        "avatar",
        &format!("v3/outfits/{outfit_id}/wear"),
        &json!({}),
    )?;
    ensure!(result.success, "Roblox didn't put this outfit on.");
    Ok(())
}

pub fn picture_url(user_id: u64) -> anyhow::Result<String> {
    Ok(thumbnails::urls(Thumbnail::LargeAvatar, &[user_id])
        .remove(&user_id)
        .unwrap_or_default())
}

fn with_pictures(mut items: Vec<Item>, kind: Thumbnail) -> Vec<Item> {
    let ids: Vec<u64> = items.iter().map(|item| item.id).collect();
    let mut pictures = thumbnails::urls(kind, &ids);
    for item in &mut items {
        item.picture_url = pictures.remove(&item.id).unwrap_or_default();
    }
    items
}
