//! Tests: the catalog file is the generated one, every scene token has its key and a label and an about line in English and German, and no
//! key is left over.
//!
//! Pattern: Table of cases - the files are read as text and compared with the generated catalog.

use fs_core_engine_contract::SceneToken;
use fs_module_themes::{GROUP, OWNER, key, settings_catalog};
use fs_operator_theme::SCENE_KEY_PREFIX;

const CATALOG: &str = include_str!("../../../catalog/settings.toml");
const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

#[test]
fn the_catalog_file_equals_the_generated_catalog() {
    assert_eq!(CATALOG, settings_catalog());
}

#[test]
fn every_scene_token_has_one_key_of_its_word_in_the_group() {
    let keys: Vec<String> = SceneToken::ALL.iter().map(|t| key(*t)).collect();
    assert_eq!(keys.len(), 14);
    for token in SceneToken::ALL {
        assert_eq!(key(token), format!("{OWNER}.{GROUP}.{}", token.word()));
        assert_eq!(
            CATALOG
                .matches(&format!("key = \"{}\"", key(token)))
                .count(),
            1
        );
    }
    assert_eq!(CATALOG.matches("[[setting]]").count(), keys.len());
}

#[test]
fn every_key_has_a_label_and_an_about_line_in_both_languages() {
    for (name, texts) in [("en", EN), ("de", DE)] {
        for token in SceneToken::ALL {
            for part in ["label", "about"] {
                let entry = format!("setting-{part}-{} = ", key(token));
                assert_eq!(
                    texts.lines().filter(|l| l.starts_with(&entry)).count(),
                    1,
                    "{name}: {entry}"
                );
            }
        }
    }
}

#[test]
fn the_keys_start_with_the_prefix_the_operator_reads() {
    assert_eq!(SCENE_KEY_PREFIX, format!("{OWNER}.{GROUP}."));
}
