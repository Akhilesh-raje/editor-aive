//! Built-in sample documents and templates (original text, generated in code).

use std::sync::Arc;
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{Align, Border, BorderStyle, Borders, CharProps, NumRef, Rgb, TabAlign, TabLeader, TabStop, TextColor};
use wordcraft_doc::{Block, Document, ListKind, Paragraph, PartKind, Table, para_block};

fn para(text: &str) -> Paragraph {
    Paragraph::with_text(text, CharProps::default())
}

fn styled(text: &str, style: &str) -> Paragraph {
    para(text).styled(style)
}

/// Append text with formatting to a paragraph.
fn add(p: &mut Paragraph, text: &str, props: CharProps) {
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

fn bold() -> CharProps {
    CharProps { bold: Some(true), ..Default::default() }
}
fn italic() -> CharProps {
    CharProps { italic: Some(true), ..Default::default() }
}

/// AIVE's research-paper template (our own text): title, authors, abstract, sections with a list, a table, a quote,
/// numbered steps, references, a header and a footer with page numbers. `--sample` opens it.
pub fn sample_document() -> Document {
    let mut d = Document::new();
    d.core.title = "Title of Your Research Paper".into();
    d.core.creator = "AIVE Editor".into();
    let mut b: Vec<Block> = Vec::new();
    b.push(Block::Para(styled("Title of Your Research Paper", "Title")));
    b.push(Block::Para(styled("First Author and Second Author · Department, Institution · email@example.org", "Subtitle")));
    let mut intro = para("Abstract. ");
    add(&mut intro, "State the problem", bold());
    add(&mut intro, " in one sentence, then say what you did and what you found. ", CharProps::default());
    add(&mut intro, "Keep claims as strong as your evidence", italic());
    add(
        &mut intro,
        ", and no stronger: write \"suggests\" when a single study supports a result, and give the number when you have one. End with what the result changes for the reader. Most abstracts run between 150 and 250 words.",
        CharProps::default(),
    );
    b.push(Block::Para(intro));
    b.push(Block::Para(styled("1. Introduction", "Heading1")));
    b.push(Block::Para(para("Open with the question your field has not answered yet and why it matters. Summarise what earlier studies found, cite each one where you use it, and finish the section with the aim of this paper in one or two sentences.")));
    let mut quote = styled("A claim is only as strong as the passage that supports it.", "Quote");
    quote.props.space_before = Some(12.0);
    b.push(Block::Para(quote));
    b.push(Block::Para(styled("1.1 Contributions", "Heading2")));
    let mut num = (*d.numbering).clone();
    let bullets = num.add_list(ListKind::Bullet);
    let steps = num.add_list(ListKind::Numbered);
    d.numbering = Arc::new(num);
    for (lead, rest) in [
        ("A question. ", "Name the gap this paper addresses."),
        ("A method. ", "Say how you studied it, in one line."),
        ("A result. ", "Give the main finding with its number."),
        ("A limit. ", "Say where the result may not hold."),
    ] {
        let mut p = Paragraph::new().styled("ListParagraph");
        add(&mut p, lead, bold());
        add(&mut p, rest, CharProps::default());
        p.props.numbering = Some(NumRef { num: bullets, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("2. Results", "Heading2")));
    b.push(Block::Para(para("Table 1 shows one row per condition. Replace these placeholder values with your own measurements.")));
    let rows = [
        ["Condition", "Participants", "Mean score", "Notes"],
        ["Control", "n = 40", "0.00", "Placeholder"],
        ["Treatment A", "n = 40", "0.00", "Placeholder"],
        ["Treatment B", "n = 40", "0.00", "Placeholder"],
        ["All", "n = 120", "0.00", "Placeholder"],
    ];
    let mut t = Table::new(rows.len(), 4, 468.0);
    t.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = t.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = t.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(t));
    b.push(Block::Para(styled("3. Method", "Heading2")));
    for s in [
        "Describe who took part and how they were recruited.",
        "Describe the materials and the procedure in order.",
        "Name the analysis and the software you used.",
        "Report anything you excluded, and why.",
    ] {
        let mut p = para(s).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: steps, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Discussion", "Heading1")));
    let mut m = para("Interpret the results ");
    add(&mut m, "against your question", CharProps { bold: Some(true), color: Some(TextColor::Rgb(Rgb(0x15, 0x60, 0x82))), ..Default::default() });
    add(
        &mut m,
        ", not beyond it. Compare them with the studies you cited, say what remains uncertain, and suggest the next study that would settle it. AIVE Check marks sentences whose claims became stronger than when you opened the file.",
        CharProps::default(),
    );
    b.push(Block::Para(m));
    let mut h = para("References follow your style guide. ");
    add(
        &mut h,
        "Open the AIVE library",
        CharProps { style: Some("Hyperlink".into()), link: Some("http://127.0.0.1:8000/app/".into()), ..Default::default() },
    );
    add(&mut h, " to check each source.", CharProps::default());
    b.push(Block::Para(h));
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    // Footer: centred page number.
    let mut f = Paragraph::new().styled("Footer");
    f.props.align = Some(Align::Center);
    let _ = f.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(f)]);
    d.last_section.footers.default = Some(fid);
    let mut hd = styled("Title of Your Research Paper\t\tDraft", "Header");
    hd.props.borders = Some(Borders {
        bottom: Some(Border { style: BorderStyle::Single, width: 0.5, color: Some(Rgb(0xBF, 0xBF, 0xBF)), space: 4.0 }),
        ..Default::default()
    });
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
    d
}

/// A block-style letter.
pub fn letter() -> Document {
    let mut d = Document::new();
    let lines: Vec<Paragraph> = vec![
        styled("Your Full Name", "Title"),
        para("Department · Institution · Street, City · name@example.org"),
        para(""),
        para(&crate::cmd::insert::format_date("MMMM d, yyyy")),
        para(""),
        para("Name of the person you write to"),
        para("Their role and institution"),
        para("Their address"),
        para(""),
        para("Dear (name),"),
        para("Say in the first sentence why you are writing. Give one fact per paragraph, and end by asking for the one thing you need."),
        para("With thanks,"),
        para(""),
        para("Your Full Name"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// A one-page résumé.
pub fn resume() -> Document {
    let mut d = Document::new();
    let mut b: Vec<Block> =
        vec![Block::Para(styled("Your Full Name", "Title")), Block::Para(para("Research role · name@example.org · profile link"))];
    for (head, items) in [
        ("Research", vec![("Current position, institution", "year – present"), ("Earlier position, institution", "year – year")]),
        ("Education", vec![("Degree, subject, institution", "year")]),
        ("Publications", vec![("Author list, title, venue", "year")]),
    ] {
        b.push(Block::Para(styled(head, "Heading1")));
        for (what, when) in items {
            let mut p = para(what);
            p.props.tabs = Some(vec![TabStop { pos: 468.0, align: TabAlign::Right, leader: TabLeader::None }]);
            if !when.is_empty() {
                add(&mut p, &format!("\t{when}"), italic());
            }
            b.push(Block::Para(p));
        }
    }
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// A report with a cover heading and sections.
pub fn report() -> Document {
    let mut d = Document::new();
    let b: Vec<Block> = vec![
        Block::Para(styled("Report Title", "Title")),
        Block::Para(styled("Subtitle or date", "Subtitle")),
        Block::Para(styled("Summary", "Heading1")),
        Block::Para(para("Give the main finding first, then the two facts that support it.")),
        Block::Para(styled("Background", "Heading1")),
        Block::Para(para("Say what question this report answers and why it was asked.")),
        Block::Para(styled("Findings", "Heading1")),
        Block::Para(styled("First finding", "Heading2")),
        Block::Para(para("Name the source of each number you give.")),
        Block::Para(styled("Recommendations", "Heading1")),
        Block::Para(para("Say who should do what next, and by when.")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        for d in [sample_document(), letter(), resume(), report()] {
            assert!(d.word_count() > 5);
            let l = wordcraft_layout::layout(&d, &mut wordcraft_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty());
        }
    }
}
