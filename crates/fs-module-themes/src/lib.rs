//! `fs-module-themes`: the module that stores themes. First head: the settings group `3d` (see [`catalog`]), the look of a 3D scene as settings
//! of a person and of a device, generated from the scene tokens of the engine contract.
//!
//! Pattern: Generated Registry (the catalog is data made from one table).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod catalog;

pub use catalog::{GROUP, OWNER, VALUE_MAX_LENGTH, key, settings_catalog};
