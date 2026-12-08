"""AIVE gate (e): open and save with no edits keeps every theme-font reference. Fails on upstream, passes on the fork.
Run from AIVE's services/api: ALLOW_DEFAULT_SECRET=true PYTHONPATH=. .venv/bin/python -B ~/Documents/aive-editor/aive/test_theme_fonts.py <editor folder with target/release>"""
import collections, os, re, sys, tempfile, zipfile
from pathlib import Path
from docx import Document
from app.modules.wordcraft import client

os.environ["WORDCRAFT_REF"] = sys.argv[1]
SLOTS = rb'(asciiTheme|hAnsiTheme|eastAsiaTheme|cstheme)="(\w+)"'

def slots(path):
    with zipfile.ZipFile(path) as z:
        return collections.Counter(re.findall(SLOTS, z.read("word/styles.xml") + z.read("word/document.xml")))

with tempfile.TemporaryDirectory() as folder:
    source, saved = Path(folder) / "made-up.docx", Path(folder) / "saved.docx"
    document = Document()                          # python-docx's template uses theme fonts in its styles
    document.add_heading("A made-up heading", 1)
    document.add_paragraph("A made-up sentence.")
    document.save(source)
    with client.WordCraft(folder) as editor:
        editor.call("open_document", path=str(source))
        editor.call("execute", command="file.save", params={"path": str(saved), "copy": True})   # the writer itself: an export, not Safe save
    before, after = slots(source), slots(saved)
    print(f"theme references: {sum(before.values())} before, {sum(after.values())} after")
    assert before, "the made-up file has no theme references"
    lost = before - after
    assert not lost, f"lost: {dict(lost)}"
    print("PASS")
