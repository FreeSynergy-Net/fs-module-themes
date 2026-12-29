//! `fs-module-themes`: the module that stores themes. First head: the settings group `3d`, the look of a 3D scene as settings of a person and
//! of a device. The catalog file `catalog/settings.toml` is GENERATED from the scene tokens of the engine contract (`SceneToken::ALL`): one key
//! `module.themes.3d.<word>` per token, so the catalog and the list cannot drift apart (a test holds them equal).
//!
//! Every key is a STRING holding exactly the CSS value text of its token (`0.35`, `45deg`, `#102030`, `bloom`); the one reader
//! `TokenValue::parse_kind` with the per-token range decides if it is valid, the catalog never does. The default is the EMPTY string, which
//! means unset: the theme operator skips it and the value of the layer below stays.
//!
//! Pattern: Generated Registry (the catalog is data made from one table).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

use std::fmt::Write as _;

use fs_core_engine_contract::SceneToken;

/// The owner of the settings of this module.
pub const OWNER: &str = "module.themes";
/// The group of the 3d settings.
pub const GROUP: &str = "3d";
/// The most characters of a stored value (a colour with alpha is nine, an angle with decimals is less than sixteen).
pub const VALUE_MAX_LENGTH: usize = 16;

/// The key of the setting of a scene token.
#[must_use]
pub fn key(token: SceneToken) -> String {
    format!("{OWNER}.{GROUP}.{}", token.word())
}

/// The text of `catalog/settings.toml`, generated from [`SceneToken::ALL`].
#[must_use]
pub fn settings_catalog() -> String {
    let mut text = String::from("version = \"0.1\"\n");
    for token in SceneToken::ALL {
        write!(
            text,
            "\n[[setting]]\nowner = \"{OWNER}\"\nkey = \"{}\"\nschema = {{ type = \"string\", default = \"\", maxLength = {VALUE_MAX_LENGTH} }}\ngroup = \"{GROUP}\"\n",
            key(token)
        )
        .expect("a string takes text");
    }
    text
}
