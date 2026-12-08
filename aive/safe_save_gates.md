# Safe save: gates (committed 2026-12-09, before its code; owner's decision, no patch 007)
| Gate | Pass mark |
|---|---|
| S-a Path | the editor's Save writes through AIVE's DOCX patcher by a new local endpoint: paragraph text edits applied to the original package; the WordCraft writer is never used for Save |
| S-b Faithful | gate (f) re-run through Safe save on all copies: every untouched part byte-equal; theme-colour references (2241 in the test file) and the table, numbering and revision-id counts unchanged; also on a made-up file with tracked changes |
| S-c Refusal | formatting changes, inserted or deleted paragraphs and table edits are refused with a message naming the unsupported change; never a silent lossy save. If a paragraph cannot be mapped to the original without ambiguity, that edit is refused, not guessed |
| S-d Export | the old writer remains only as "Export copy (may lose formatting)", always to a new file, never over the original, with the warning shown |
| S-e Looks | LibreOffice renders of the original and a WordCraft-writer copy of two documents; say which lost families visibly change the page |
