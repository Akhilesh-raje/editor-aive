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
