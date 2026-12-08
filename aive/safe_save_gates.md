# Safe save: gates (committed 2026-12-09, before its code; owner's decision, no patch 007)
| Gate | Pass mark |
|---|---|
| S-a Path | the editor's Save writes through AIVE's DOCX patcher by a new local endpoint: paragraph text edits applied to the original package; the WordCraft writer is never used for Save |
| S-b Faithful | gate (f) re-run through Safe save on all copies: every untouched part byte-equal; theme-colour references (2241 in the test file) and the table, numbering and revision-id counts unchanged; also on a made-up file with tracked changes |
| S-c Refusal | formatting changes, inserted or deleted paragraphs and table edits are refused with a message naming the unsupported change; never a silent lossy save. If a paragraph cannot be mapped to the original without ambiguity, that edit is refused, not guessed |
| S-d Export | the old writer remains only as "Export copy (may lose formatting)", always to a new file, never over the original, with the warning shown |
| S-e Looks | LibreOffice renders of the original and a WordCraft-writer copy of two documents; say which lost families visibly change the page |

## Results
**S-e, 2026-12-09, LibreOffice 26.2.5, WordCraft-writer copies from the fork:**
- Master Vision (theme colours and fonts): 4 pages before and after; page images differ by a handful of pixels. Losing the theme references does not change this page's look, because each colour is written as a plain value (a later change of theme would not recolour it).
- Internship report: **20 pages become 19**. Visible on the pages compared (1, 3, 6, 7): the space above headings shrinks, so text moves up and later page breaks change. Which lost or rewritten property causes it is not confirmed.
- Word itself not checked.
