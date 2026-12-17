# STATUS (2026-12-18)
Passes: workspace compiles (`cargo check --workspace --all-targets`); aive_safe_save (2 tests, incl. decision 12); wordcraft-docx 458/459; engine lib 1894+ (recovery::desktop 25/25).
Fails (names only): docx `roundtrip::settings_core_theme_round_trip`; engine lib: `tests::markdown_saved_as_markdown_moves_to_the_new_file`, `tests::word_2003_xml_saves_through_the_save_commands`, `tests::an_if_unchanged_save_leaves_a_file_another_program_changed`, `tests::pdf_save_with_metric_notices_respects_password_policy`, `tests::one_page_is_restored_when_the_document_is_reopened`, `file_access::tests::commands_do_not_touch_the_file_system_themselves`, `cmd::packs::tests::swiss_german_and_portugal_portuguese_keep_their_languages_rules`, `tests::opening_a_named_pipe_or_device_is_refused_without_blocking`. Reasons: DECISIONS_PENDING.md.
Not run: test paper (S2), memory guard (S1), release rebuild (S3), clippy, wasm, xtask layers. Nothing pushed.
Rerun failing engine tests:  ./aive-sandbox.sh cargo test --offline --locked -p wordcraft-engine --lib
Safe-save test (needs the sandbox, it sets AIVE_BACKUPS):  ./aive-sandbox.sh cargo test --offline --locked -p wordcraft-engine --test aive_safe_save
Docx:  cargo test -p wordcraft-docx --test it settings_core_theme_round_trip
Release build:  ./aive-sandbox.sh cargo build --release --locked --offline -p wordcraft
