//! Maps 5-star characters to their signature 5-star light cone IDs.

use std::collections::BTreeMap;
use std::sync::OnceLock;

const SIGNATURE_CONES_JSON: &str = include_str!("../data/signature-light-cones.json");

fn signature_map() -> &'static BTreeMap<String, String> {
    static MAP: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        serde_json::from_str(SIGNATURE_CONES_JSON)
            .expect("embedded signature-light-cones.json must be valid")
    })
}

/// Returns the signature 5-star light cone ID for a character form, if one exists.
pub fn signature_light_cone_id(character_form_id: &str) -> Option<&'static str> {
    signature_map().get(character_form_id).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use crate::Catalog;

    use super::{signature_light_cone_id, signature_map};

    #[test]
    fn signature_cones_match_official_catalog_paths_and_uniqueness() {
        let catalog_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.m03-data/4.7.0/catalog.json");
        let Ok(json) = std::fs::read_to_string(&catalog_path) else {
            return;
        };
        let catalog = Catalog::from_json(&json).expect("catalog should parse");
        let map = signature_map();
        let mut seen_cones = BTreeSet::new();

        for (char_id, character) in &catalog.characters {
            if character.rarity == 5 && !char_id.starts_with("trailblazer.") {
                let cone_id = signature_light_cone_id(char_id)
                    .unwrap_or_else(|| panic!("missing signature cone for {char_id}"));
                let cone = catalog
                    .light_cones
                    .get(cone_id)
                    .unwrap_or_else(|| panic!("unknown cone {cone_id} for {char_id}"));
                assert_eq!(cone.rarity, 5, "signature cone {cone_id} must be 5-star");
                assert_eq!(
                    cone.path, character.path,
                    "path mismatch for {char_id} ({}) vs {cone_id} ({})",
                    character.path, cone.path
                );
                assert!(
                    seen_cones.insert(cone_id),
                    "duplicate signature cone {cone_id} mapped to {char_id}"
                );
            } else {
                assert!(
                    signature_light_cone_id(char_id).is_none(),
                    "unexpected signature cone for non-5-star/trailblazer {char_id}"
                );
            }
        }

        assert_eq!(map.len(), seen_cones.len());
    }
}
