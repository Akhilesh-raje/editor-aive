# AIVE Editor shell: gates (committed 2026-12-09, before any change to upstream files)

A temporary shell (AIVE-ARCH-001 Layer A), forked from storytold/wordcraft 244df003a1b7 with craft-libs at its pinned revision 476e89cae7da. Private and local; never kernel code.

| Gate | Pass mark |
|---|---|
| (a) Build | builds with one command on Linux |
| (b) Name | application name, window title, icons and About say "AIVE Editor"; About and NOTICE credit "WordCraft by the ArtCraft team"; upstream LICENSE files verbatim |
| (c) No ArtCraft | no ArtCraft name or logo anywhere user-facing (grep proof) |
| (d) Local only | language-pack downloads and every non-localhost network call disabled (grep and test) |
| (e) Patch: theme fonts | theme-font references survive save; the test fails on upstream and passes on the fork |
| (f) Open and save | open and save with no edits on copies of the three gate-(i) files and the research-package .docx files: untouched parts byte-equal, or listed with the reason |
| (g) Patch record | every change to upstream files is a numbered patch in PATCHES.md |

Note (before any change): (b) requires the credit "WordCraft by the ArtCraft team", so (c) allows the ArtCraft name in that credit (About and NOTICE) and in the upstream licence files, and nowhere else the user can see.

## Results, 2026-12-09
| Gate | Result | Evidence |
|---|---|---|
| (a) Build | **PASS** | `./aive-sandbox.sh cargo build --release --offline -p wordcraft -p wordcraft-cli` (dependencies fetched earlier) |
| (b) Name | **PENDING** | changed in source and icons, built; the window and About have not been seen on screen |
| (c) No ArtCraft | **PASS** (source and files) | in app and library source the name remains only in the credit (`credits.rs`); every icon and logo file replaced. Not checked on screen; upstream docs and packaging scripts still mention it |
| (d) Local only | **PASS** | `crates/engine/tests/aive_local_only.rs`; the only HTTP library in the tree is the patched ureq. Local sockets (Zotero, speech, agent control) are loopback in the source |
| (e) Theme fonts | **PASS** | `aive/test_theme_fonts.py`: upstream 288 to 72 references, fork 288 to 288; the four research documents 576 to 576 (upstream 360) |
| (f) Open and save | **FAIL** | five files: no part lost, but the editor rewrites parts from its own model (research files 11 of 17 parts differ; Internship report 10 of 11 and 3 added). Real losses in `styles.xml`: theme colours (1277 `themeColor` and 469 `themeFill` to 0) and revision ids. Do not treat a save from this editor as faithful |
| (g) Patch record | **PASS** | PATCHES.md 001 to 005 |

## AIVE panel (committed 2026-12-09, before its code)
| Gate | Pass mark |
|---|---|
| P-a Lists | a side panel lists the document's paragraphs, each with its Claim Lock result and evidence verdict, from the AIVE API at 127.0.0.1:8000 only |
| P-b Offline | with the API down the panel shows "AIVE offline" and the editor still works |
| P-c Read only | the panel never changes the document |
| P-d Boundary | no WordCraft type crosses into AIVE; the bridge speaks AIVE's HTTP contract |
| P-e Real file | works on a copy of the Internship report |

## Theme colours (patch 007), 2026-12-09
`aive/test_theme_colours.py`: upstream keeps 0 of 2241 theme-colour references. Not patched yet: the shared library (`craft-docx`) turns each theme colour into a plain colour when reading and has no code to write one, so patch 001's method (add fields in this repository) cannot work.

## Also lost or rewritten on save (separate from theme colours; five gate (f) files)
Fewer occurrences after saving, by element or attribute; not each one proven to change appearance: `w:tblPr` 2184, `w:rsid` 644 and `w:rsidR`/`RPr`/`Sect`, `w:tblInd` 401, `w:spacing` with `after`/`before`/`line` 280, `w:shd`/`fill` 218, `w:tcPr` 196 (these look like conditional table-style formatting), `w:unhideWhenUsed` 56, `w:hint` 16, `w:tblLayout` 9, `w:numPr` 4, `w:fldSimple` 2 (may be rewritten as a complex field).

### Panel results, 2026-12-09
| Gate | Result | Evidence |
|---|---|---|
| P-a Lists | **PENDING** | endpoint answers (AIVE tests) and the panel's line formatting is tested; the panel has not been seen on screen |
| P-b Offline | **PENDING** | an unreachable API shows "AIVE offline" in the code; not run |
| P-c Read only | **PASS** | `show` takes `&WordApp`: the compiler forbids changing the document |
| P-d Boundary | **PASS** | only strings and JSON cross; `POST /api/editor/check` |
| P-e Real file | **PARTIAL** | the endpoint answered all 163 paragraphs of the Internship report copy in 0.24 s; not through the panel itself |

### Editor actions, 2026-12-09
TC6, EA1, EA2: **PENDING on screen.** "Run checks", "Export as IEEE" and "Suggest as tracked change" are built into the panel; their AIVE endpoints are tested there (8 tests) and "a copy never replaces a file" here. None has been clicked: the editor has not been opened on screen.

## Redesign (committed 2026-12-10, before its code)
| Gate | Pass mark |
|---|---|
| R-a Leftovers | app ID `app.aive.editor` (window class, .desktop file, icon names); settings move from `~/.config/wordcraft` to `~/.config/aive-editor` with a one-time migration that never deletes the old folder; no community link; the sample template is AIVE's own research paper; `grep -rniI "storyteller\|artcraft\|discord\|studio handbook"` over user-facing code and assets finds only the licence credit in About and NOTICE (gate (b) requires it) |
| R-b Names | tabs Write / Add / Page / Sources / Revise / Research / View; Mailings, Developer, Draw (and others not on that list) hidden by default and still reachable through Customize Ribbon; "Editor" shown as AIVE Check, Dictate as Voice, Format Painter as Copy style, No Spacing as Compact; the style gallery shows each style's name in its own font; new documents use Source Serif 4; UI in Inter; both fonts in ASSET_REGISTER.md; a slimmer command bar (smaller icons, no group titles) |
| R-c Layout | collapsible outline of the headings on the left (click jumps); AIVE panel on the right with tabs Check · Evidence · Suggestions · Versions |
| R-d Real data | status pill Connected / Starting / Offline with the reason, and a working Start AIVE / Reconnect; Check: a card per paragraph with a word, a shape and a colour, click jumps; Evidence: library passages with source and page (page "unknown" when the source has none) for the selected paragraph; Suggestions: preview of the tracked change, Accept writes a tracked copy, Dismiss; Versions: the backups in `~/.aive/editor-backups` for this document. No score or percentage that AIVE does not compute |
| R-e Wording | Save reads "Save (keeps everything you didn't change)"; each export format is named with the list of what it cannot keep; the status bar shows save state and AIVE state |
| R-f Tokens | one token set, light and dark separately, one accent, 8 px grid, rounded panels, visible focus ring; every text/background pair ≥ 4.5:1 and every control boundary ≥ 3:1 checked by a script; written to docs/design/TOKENS.md |
| R-g Assets | every user-visible inherited icon and sample text replaced by AIVE-made or CC0/OFL assets, each in ASSET_REGISTER.md; internal test fixtures may stay |
| R-h Checks | the test suites of the changed crates pass; Safe save S-b re-run passes; every new control reachable by keyboard; screenshots of the start screen, the editor, the panel in each state, light and dark, in docs/design/editor/; a DECISIONS.md row per screen |

## Release (founder, 2026-12-10)
| Gate | Pass mark |
|---|---|
| REL-a Packaging | before any installer ships, `packaging/` contains no upstream names (storyteller, ArtCraft, Discord, WordCraft except the credit) |
| REL-b Licence | the licence named in the package metadata is decided by the founder |

### Redesign results (2026-12-10)
| Gate | Result | Evidence |
|---|---|---|
| R-a Leftovers | **PASS** | app ID, window class, .desktop and icon names are `app.aive.editor`; settings copied once to `aive-editor` (old folder kept, test `old_settings_are_copied_once_and_kept`); no community link; research-paper sample. Grep of crates/apps/assets: storyteller/artcraft/discord/studio-handbook remain only in the About credit (allowed), comments, an install-path lookup and tests. `packaging/` still has 15 upstream mentions: release gate REL-a |
| R-b Names | **PASS** | tabs Write / Add / Page / Sources / Revise / Research / View; Draw, Design, Mailings, Developer, Citations, Help hidden (Customize Ribbon); AIVE Check, Voice, Copy style, Compact; style tiles drawn in their own style; Source Serif 4 / Inter. The bar is slimmer (smaller icons, no group titles, 2 pt underline) but still two rows of small buttons beside the large ones, not one row |
| R-c Layout | **PASS** | outline (Navigation pane) open by default on the left; AIVE panel on the right with Check · Evidence · Suggestions · Versions |
| R-d Real data | **PASS** | screenshots from a made-up project in a throwaway database: Offline with the reason, Starting, Connected; Check cards (word + shape + colour); Evidence with source and page; Suggestions preview, Accept wrote `…-suggestion-1.docx` with a tracked change; Versions from real Safe save backups. No scores or percentages |
| R-e Wording | **PASS** with decision 11 | Save command named "Save (keeps everything you didn't change)" (the File side menu row reads "Save"); File › Export names what each format cannot keep (.docx measured, others stated or "not measured yet"); status bar: Not saved yet / Unsaved changes / Saving… / Saved and AIVE: state |
| R-f Tokens | **PASS** | `crates/ui-egui/aive/theme.json`, `docs/design/TOKENS.md`; `aive/tokens.py`: 70 pairs pass (text ≥ 4.5:1, controls ≥ 3:1) |
| R-g Assets | **PASS** after decision 6 | default-tab icons are Lucide 1.89.0 (ISC/MIT, 154 files registered) or AIVE's 6 own; inherited icons remain on hidden tabs and in menus not on the default tabs |
| R-h Checks | **PARTIAL** | fmt, clippy (`--no-deps`), xtask assets and layers pass; ui-egui: no failure outside the sandbox baseline; engine: 27 failures from patch 007 (decision 10); Safe save engine test passes with `AIVE_BACKUPS`; S-b re-run by tests only (the 7-file end-to-end run was not repeated: the save path did not change); keyboard: panel tabs, cards and buttons are focusable egui widgets with a focus ring, not tested by a screen reader; screenshots in `docs/design/editor/` |
