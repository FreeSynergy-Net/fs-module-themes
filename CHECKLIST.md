# fs-module-themes: open cards

1. [ ] TEMPORARY encoding: every 3d key is a string with the CSS value text (default empty = unset), because the settings catalog has only boolean, integer and string. When the catalog gets real number, angle and colour types (with a default per key), replace the encoding in ONE wave: no converter, no old string kept. Non-urgent; the card belongs to the owner of the settings catalog (`fs-settings`), the types are his.
2. [ ] Device over person: one key per token, and the catalog `place` field gives ONE place per key. If `place` cannot carry a person value and a device value of the same key, that is a card at the settings module (ruling 13143).
3. [ ] Read `catalog/settings.toml` with the catalog reader of the settings crate (`CatalogFile::parse`) in a test once the new-core settings crate has it; today the file is only held equal to the generated text.
4. [ ] The group is shown only while a frontend with `3d-scene` is installed, else one line says why; an AI may only propose a change as a draft (ruling 13125 nos. 6).
5. [ ] The kinds `stylesheet` (sheet head: fields and parts `word_written`, built through `Stylesheet::new`) and `theme` (name + stylesheet, no stored engine profile; `check_theme` per engine at load); the module REPLACES `fs-theme-base`.
6. [ ] Package pieces: `commands.toml`, `samples.toml`, `metainfo.xml`, release caller; the live path (a settings event merges again in `fs-operator-theme` and redraws, no restart).
7. [ ] Lock rule (answer of C7, 29.12.): the check job `core-family` runs only for repos named `fs-core-`, `fs-engine-`, `fs-object-`; `fs-module-themes` is not one of them, so the library gate holds and no `Cargo.lock` is committed. If the repo is ever renamed into one of those prefixes, it needs a lock or an entry in `lock_pending` of the tool data.

