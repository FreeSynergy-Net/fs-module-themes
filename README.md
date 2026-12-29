# fs-module-themes

The module that stores themes for FreeSynergy. It REPLACES the legacy program `fs-theme-base` (no migration; the first release notes say so).

First head: the settings group `3d`, the look of a 3D scene (light, camera, fog, material, post effect) as settings of a person and of a device. The catalog `catalog/settings.toml` is generated from the scene tokens of the engine contract; a test holds the file and the list equal. Every key is a string with the CSS value text of its token; empty means unset and falls through to the theme (the merge is done in `fs-operator-theme`).

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
