# Safe save: gates (committed 2026-12-09, before its code; owner's decision, no patch 007)
| Gate | Pass mark |
|---|---|
| S-a Path | the editor's Save writes through AIVE's DOCX patcher by a new local endpoint: paragraph text edits applied to the original package; the WordCraft writer is never used for Save |
| S-b Faithful | gate (f) re-run through Safe save on all copies: every untouched part byte-equal; theme-colour references (2241 in the test file) and the table, numbering and revision-id counts unchanged; also on a made-up file with tracked changes |
| S-c Refusal | formatting changes, inserted or deleted paragraphs and table edits are refused with a message naming the unsupported change; never a silent lossy save. If a paragraph cannot be mapped to the original without ambiguity, that edit is refused, not guessed |
| S-d Export | the old writer remains only as "Export copy (may lose formatting)", always to a new file, never over the original, with the warning shown |
| S-e Looks | LibreOffice renders of the original and a WordCraft-writer copy of two documents; say which lost families visibly change the page |
| S-f External change (added by the owner before the end-to-end run) | the original is recorded at open (SHA-256 or its exact bytes); if the file on disk differs at Save, Save is refused with a message that it was changed outside AIVE Editor, offering to save as a copy. Test: open, change the file outside, edit, Save: refused and the outside change intact |
| S-g Atomic write (added with S-f) | write a temporary file in the same folder, re-open and validate it, then rename over the original; keep the previous version as a backup in a sidecar folder (not next to the original, not in git). Test: a write stopped midway leaves the original unchanged. Added by the owner: fsync the temporary file before the rename and the folder after it; delete left-over AIVE temporary files at the next open; keep at most the last 10 backups per document, oldest removed first |

Known v1 limit: paragraphs containing tracked changes cannot be edited in AIVE Editor yet (K2 adds this).

## Results
**S-e, 2026-12-09, LibreOffice 26.2.5, WordCraft-writer copies from the fork:**
- Master Vision (theme colours and fonts): 4 pages before and after; page images differ by a handful of pixels. Losing the theme references does not change this page's look, because each colour is written as a plain value (a later change of theme would not recolour it).
- Internship report: **20 pages become 19**. Visible on the pages compared (1, 3, 6, 7): the space above headings shrinks, so text moves up and later page breaks change. Which lost or rewritten property causes it is not confirmed.
- Word itself not checked.

**S-a to S-d, S-f, S-g, 2026-12-09:**
| Gate | Result | Evidence |
|---|---|---|
| S-a | **PASS** | every non-export save goes through `aive_save` (`cmd/file.rs`); end to end through the real endpoint |
| S-b | **PASS** | seven files (four research documents, Internship report copy, SYNTHETIC tracked-changes file, made-up theme-colour file): unchanged save leaves every part byte-equal; after one typed edit only `word/document.xml` differs, only in `<w:t>` text; theme, table, numbering, revision-id and ins/del counts identical. LibreOffice/Word not opened for these copies |
| S-c | **PASS** | `tests/aive_safe_save.rs` and AIVE `tests/test_editor_check.py`: new paragraphs, formatting, ambiguous twins, tracked-change paragraphs refused |
| S-d | **PARTIAL** | an export writes a new file only; the warning is a permanent line in the AIVE panel and the refusal messages, not a prompt at the moment of export |
| S-f | **PASS** | outside change refused, outside bytes intact (engine test) |
| S-g | **PASS** with a limit | temporary file, read back, rename; fsync of file and folder (not testable here); left-overs removed at open; 10 backups per document. The midway stop is simulated by a failing check, not a killed process |
