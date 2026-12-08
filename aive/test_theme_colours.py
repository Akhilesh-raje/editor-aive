"""AIVE patch 007: open and save with no edits keeps every theme-colour reference, in text, shading and borders. Fails on upstream.
Run from AIVE's services/api: ALLOW_DEFAULT_SECRET=true PYTHONPATH=. .venv/bin/python -B ~/Documents/aive-editor/aive/test_theme_colours.py <editor folder with target/release>"""
import collections, os, re, sys, tempfile, zipfile
from pathlib import Path
from docx import Document
from docx.oxml.ns import nsdecls
from docx.oxml import parse_xml
from app.modules.wordcraft import client

os.environ["WORDCRAFT_REF"] = sys.argv[1]
ATTRS = rb'\bw:(themeColor|themeTint|themeShade|themeFill|themeFillTint|themeFillShade)="(\w+)"'

def references(path):
    """(part, element, attribute, value) -> count, over the styles and the body."""
    out = collections.Counter()
    with zipfile.ZipFile(path) as z:
        for part in ("word/styles.xml", "word/document.xml"):
            for element, rest in re.findall(rb"<w:(\w+)\b([^<>]*)>", z.read(part)):
                for name, value in re.findall(ATTRS, rest):
                    out[(part[5:-4], element.decode(), name.decode(), value.decode())] += 1
    return out

with tempfile.TemporaryDirectory() as folder:
    source, saved = Path(folder) / "made-up.docx", Path(folder) / "saved.docx"
    document = Document()
    run = document.add_paragraph().add_run("A made-up coloured sentence.")
    run._r.get_or_add_rPr().append(parse_xml(f'<w:color {nsdecls("w")} w:val="1F497D" w:themeColor="text2" w:themeTint="BF"/>'))
    paragraph = document.add_paragraph("A made-up shaded, bordered paragraph.")
    pPr = paragraph._p.get_or_add_pPr()
    pPr.append(parse_xml(f'<w:pBdr {nsdecls("w")}><w:top w:val="single" w:sz="8" w:space="1" w:color="4F81BD" w:themeColor="accent1" w:themeShade="BF"/></w:pBdr>'))
    pPr.append(parse_xml(f'<w:shd {nsdecls("w")} w:val="clear" w:color="auto" w:fill="DBE5F1" w:themeFill="accent1" w:themeFillTint="33"/>'))
    document.add_table(rows=1, cols=1, style="Light Shading Accent 1").rows[0].cells[0].text = "made-up cell"
    document.save(source)
    with client.WordCraft(folder) as editor:
        editor.call("open_document", path=str(source))
        editor.call("execute", command="file.save", params={"path": str(saved), "copy": True})   # the writer itself: an export, not Safe save
    before, after = references(source), references(saved)
    lost = before - after
    print(f"theme-colour references: {sum(before.values())} before, {sum((before & after).values())} kept")
    assert before, "the made-up file has no theme colours"
    assert not lost, f"lost {sum(lost.values())}, e.g. {list(lost)[:6]}"
    print("PASS")
