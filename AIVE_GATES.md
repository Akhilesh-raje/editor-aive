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
