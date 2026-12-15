---
{"approved_at":1797150551.210471,"id":"core-high-fan-in-modules","kind":"decision","origin_session":"auto-scan","pinned":false,"source_hashes":["4d477088f882eb1ddb0fb457","594788b7799d4a4386b6dce6","ea6d3512a92a541c69140e13","8b1cc9d2c922c7d79b991831"],"sources":["crates/eayui-core/src/lib.rs","crates/eayui-core/src/text/mod.rs","crates/eayui-components/src/lib.rs","crates/eayui-docs/src/previews/mod.rs"],"title":"Core high-fan-in modules"}
---
# Core high-fan-in modules

Central shared modules imported across the codebase: crates/eayui-core/src/lib.rs (323 importers), crates/eayui-core/src/text/mod.rs (189 importers), crates/eayui-components/src/lib.rs (176 importers), crates/eayui-docs/src/previews/mod.rs (74 importers), crates/eayui-docs/src/catalog/mod.rs (37 importers). Check callers via the cortex tool before changing their public signatures.
