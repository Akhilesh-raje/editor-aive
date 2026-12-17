# Decisions waiting for the founder (redesign run, 2026-12-10; conservative choice taken meanwhile)
| No. | Question | Choice taken |
|---|---|---|
| 1 | Licence named in the Linux package metadata (`metainfo.xml.in`) for AIVE Editor | left as upstream wrote it (MIT OR Apache-2.0); packaging is not built here |
| 2 | Upstream names (ArtCraft, Discord, storyteller) remain in 15 packaging scripts and installer files (`packaging/`), which AIVE does not build or ship (it builds with cargo only) | left; to be rewritten or deleted when AIVE ships an installer |
| 3 | "Editor" renamed AIVE Check: should it open the spelling pane (what the old button did) or AIVE's checks? | AIVE Check opens the AIVE panel's Check tab; spelling stays under Revise › Spelling |
| 4 | Tabs not on the list (Draw, Design, Mailings, Developer, Citations, Help) | hidden by default (Customize Ribbon shows them again); nothing deleted. The Research tab holds AIVE's commands |
| 5 | Heading font | Source Serif 4 for headings and body (one family) |
| 6 | Replacing all 329 inherited interface icons (R-g): no general icon set is CC0 or OFL that I know of, and drawing 329 is a project of its own | 6 new AIVE icons drawn for AIVE's own commands; the inherited set stays for now (R-g PARTIAL). Choose: draw the set (about 120 are on the tabs shown by default), or accept an MIT/ISC-licensed set (outside the rule as written) |
| 7 | The outline on the left is the existing Navigation pane (Headings), open by default | reused, not a new pane |
| 8 | Start AIVE from the sandboxed editor needs a helper outside the sandbox | `aive/aive-starter.py`, started by `aive-editor.sh --with-aive`; it only runs AIVE's own run.sh when /health does not answer |
| 9 | Versions tab: what "restore" does | writes the chosen save as a new copy beside the document; it never replaces the file |

## Answered 2026-12-10 (founder)
- #6: rule 1 allows permissive open licences (MIT, ISC, Apache) when recorded; CC0/OFL was a preference. The icons on the tabs shown by default go to Lucide (ISC), version pinned, licence read and recorded in DEPENDENCY_REGISTER.md and ASSET_REGISTER.md; AIVE's 6 own icons stay; inherited icons stay only on hidden tabs. Plan: replace Lucide with AIVE-drawn icons over time.
- #1, #2: accepted, with a release gate (AIVE_GATES.md, "Release").
- #3, #4, #5, #7, #8, #9: accepted as chosen.

## Open 2026-12-10
| # | Question | Default chosen |
|---|---|---|
| 10 | 27 engine tests fail and have since patch 007 (Safe save, 2026-12-09), none from the redesign: 23 upstream tests save a new or non-.docx file through `file.save`/`file.saveAs`, which Safe save refuses by design; 1 Safe save test expects a file recorded when opened (the AIVE_BACKUPS one passes with the variable set); `commands_do_not_touch_the_file_system_themselves` flags `aive_save.rs`; 2 are sandbox-only (no craft-i18n hyphenation data, named-pipe timeout). Fixing them means rewriting upstream tests to expect the refusal, or routing Safe save's file access through `crate::io` | left as they are: tests are not weakened without the founder; listed here as BLOCKED |
| 11 | "Save (keeps everything you didn't change)" made File's side menu 363 pt wide instead of its 200 pt rail | the side menu row reads "Save"; the full wording is the Save command's own name (tooltips, Quick Access Toolbar, command list, keyboard help) and the AIVE panel's footer |

## Overnight run 2026-12-18
Engine lib tests that still fail under the new Save routing. They encode the OLD rule (Save writes any format); I did not rewrite them, since that changes what they guard:
- tests::markdown_saved_as_markdown_moves_to_the_new_file, tests::word_2003_xml_saves_through_the_save_commands: Save As to .md/.xml is now refused (use Export).
- tests::an_if_unchanged_save_leaves_a_file_another_program_changed, tests::pdf_save_with_metric_notices_respects_password_policy: "a copy over the file is the file now" conflicts with "an export never overwrites".
Decide: keep those behaviours via Export, or move these tests to the Export path.
Not caused by routing (need a look): file_access lint flags aive_save.rs:123 std::fs use; one_page_is_restored_when_the_document_is_reopened; German hyphenation (needs craft-i18n); named-pipe test times out in the sandbox.
