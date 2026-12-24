//! Assets index (`assets/indexes/<id>.json`) parsing.

use std::collections::HashMap;

use serde::Deserialize;

use crate::minecraft::manifest::ASSET_OBJECT_BASE;

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndex {
    #[serde(default)]
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    #[serde(default)]
    pub size: u64,
}

impl AssetIndex {
    pub fn total_size(&self) -> u64 {
        self.objects.values().map(|object| object.size).sum()
    }

    /// Unique objects: several logical assets can point at the same hash.
    pub fn unique_objects(&self) -> Vec<&AssetObject> {
        let mut seen: HashMap<&str, &AssetObject> = HashMap::new();
        for object in self.objects.values() {
            seen.entry(object.hash.as_str()).or_insert(object);
        }
        seen.into_values().collect()
    }
}

/// `assets/objects/<first two hash chars>/<hash>` — the path layout Mojang
/// expects, relative to the game directory.
pub fn object_relative_path(hash: &str) -> String {
    let prefix = &hash[..2.min(hash.len())];
    format!("assets/objects/{prefix}/{hash}")
}

pub fn object_url(hash: &str) -> String {
    format!("{ASSET_OBJECT_BASE}/{}/{}", &hash[..2.min(hash.len())], hash)
}
