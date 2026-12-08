# Changes to upstream files (base: storytold/wordcraft 244df003a1b7)

| No. | Change | Where | After an upstream merge |
|---|---|---|---|
| 001 | Theme-font references survive save (`asciiTheme`, `hAnsiTheme`, `cstheme`) | `crates/doc/src/props/char_props.rs`; test `aive/test_theme_fonts.py` | re-apply; run the test |
| 002 | The HTTP library refuses every non-loopback address and any proxy | `aive/ureq/` (ureq 3.5.0 copy, one check in `src/run.rs`), `Cargo.toml`, `Cargo.lock`, test `crates/engine/tests/aive_local_only.rs` and its dev-dependency | keep the copy at the version `Cargo.lock` asks for |
| 003 | Visible name "AIVE Editor" | `apps/`, `crates/{ui-egui,mcp,engine}` | re-run `python3 aive/rename.py` |
| 004 | No ArtCraft links or community button; credit "Based on WordCraft by the ArtCraft team"; sample link and MCP website removed | `credits.rs`, `title_bar.rs`, `commands.rs`, `sample.rs`, `mcp/src/server.rs`, `NOTICE` | re-apply |
| 005 | AIVE icon in place of every WordCraft icon and ArtCraft logo file | `assets/app-icon/`, `docs/brand/*.png,*.svg` | `python3 aive/icons.py` |

New files, not patches: `AIVE_GATES.md`, `PATCHES.md`, `DEPENDENCY_REGISTER.md`, `aive-sandbox.sh`, `aive-editor.sh`, `aive/`.
