# Changes to upstream files (base: storytold/wordcraft 244df003a1b7)

| No. | Change | Where | After an upstream merge |
|---|---|---|---|
| 001 | Theme-font references survive save (`asciiTheme`, `hAnsiTheme`, `cstheme`) | `crates/doc/src/props/char_props.rs`; test `aive/test_theme_fonts.py` | re-apply; run the test |
| 002 | The HTTP library refuses every non-loopback address and any proxy | `aive/ureq/` (ureq 3.5.0 copy, one check in `src/run.rs`), `Cargo.toml`, `Cargo.lock`, test `crates/engine/tests/aive_local_only.rs` and its dev-dependency | keep the copy at the version `Cargo.lock` asks for |
| 003 | Visible name "AIVE Editor" | `apps/`, `crates/{ui-egui,mcp,engine}` | re-run `python3 aive/rename.py` |
| 004 | No ArtCraft links or community button; credit "Based on WordCraft by the ArtCraft team"; sample link and MCP website removed | `credits.rs`, `title_bar.rs`, `commands.rs`, `sample.rs`, `mcp/src/server.rs`, `NOTICE` | re-apply |
| 005 | AIVE icon in place of every WordCraft icon and ArtCraft logo file | `assets/app-icon/`, `docs/brand/*.png,*.svg` | `python3 aive/icons.py` |
| 006 | AIVE side panel (reads the document; its actions write new files only), calls 127.0.0.1:8000 | `crates/ui-egui/src/aive_panel.rs`, `lib.rs`, `app/frame.rs`, `Cargo.toml` | re-apply the two lines in `lib.rs` and `frame.rs` |
| 007 | Safe save: `file.save` patches the original .docx through AIVE; the writer is used only for exports to a new file | `crates/engine/src/aive_save.rs`, `cmd/file.rs`, `lib.rs`, `Cargo.toml`; test `tests/aive_safe_save.rs` | re-apply the block in `cmd/file.rs`; run the test |

New files, not patches: `AIVE_GATES.md`, `PATCHES.md`, `DEPENDENCY_REGISTER.md`, `aive-sandbox.sh`, `aive-editor.sh`, `aive/`.
