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
