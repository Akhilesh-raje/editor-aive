//! AIVE patch 006: a read-only side panel. It sends the body's paragraph text to the AIVE app on this machine and shows
//! what AIVE knows about each. It takes `&WordApp`, so it cannot change the document. Only 127.0.0.1 is called.
//! Its actions (checks, IEEE export, a suggestion as a tracked change) only read, or write a NEW file beside the document.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use egui::{Color32, RichText, Ui};
use serde_json::{Value, json};

use crate::WordApp;

const API: &str = "http://127.0.0.1:8000/api/editor/";
const AGAIN: Duration = Duration::from_secs(3);

#[derive(Default)]
struct State {
    document: Option<PathBuf>,
    /// The paragraphs as first seen for this document: what Claim Lock compares with.
    opened: Vec<String>,
    sent: Vec<String>,
    asked: Option<Instant>,
    waiting: bool,
    /// `None` until the first answer; `Err` while AIVE can't be reached.
    answer: Option<Result<Value, String>>,
    /// What the last action said.
    message: String,
    /// A suggestion being typed: the paragraph's number, its text, and the suggested text.
    draft: Option<(usize, String, String)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn paragraphs(app: &WordApp) -> Vec<String> {
    app.session.doc.body.iter().filter_map(|b| b.as_para()).map(|p| p.text.clone()).collect()
}

/// The reply's bytes, or what to tell the person.
fn post(what: &str, body: &Value) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).proxy(None).http_status_as_error(false).build().into();
    let reply = agent.post(format!("{API}{what}")).header("content-type", "application/json").send(body.to_string()).map_err(|_| "AIVE offline".to_string())?;
    let ok = reply.status().as_u16() == 200;
    let mut out = Vec::new();
    reply.into_body().into_reader().take(100 << 20).read_to_end(&mut out).map_err(|e| e.to_string())?;
    if ok {
        return Ok(out);
    }
    Err(serde_json::from_slice::<Value>(&out).ok().and_then(|v| v["detail"].as_str().map(str::to_string)).unwrap_or_else(|| "AIVE refused.".into()))
}

fn ask(what: &str, body: &Value) -> Result<Value, String> {
    serde_json::from_slice(&post(what, body)?).map_err(|e| e.to_string())
}

/// `<name>-<label>-N.docx` beside `document`, the first N that is free. An existing file is never written.
fn new_file(document: &Path, label: &str, bytes: &[u8]) -> Result<String, String> {
    let stem = document.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    for n in 1..1000 {
        let path = document.with_file_name(format!("{stem}-{label}-{n}.docx"));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| e.to_string())?;
                return Ok(path.file_name().unwrap_or_default().to_string_lossy().into_owned());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("There are already too many copies.".into())
}

fn say(ctx: &egui::Context, message: String) {
    if let Some(state) = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        state.message = message;
    }
    ctx.request_repaint();
}

fn checks_text(reply: &Value) -> String {
    let list = |key: &str| reply[key].as_array().cloned().unwrap_or_default();
    let mut out = vec![format!("{} quotation(s), {} library source(s) searched", list("quotations").len(), reply["sources_searched"])];
    out.extend(list("quotations").iter().map(|q| format!("Paragraph {}: quotation {}", q["paragraph"], q["status"].as_str().unwrap_or("?").replace('_', " "))));
    out.push(format!("{} reference(s) read", list("references").len()));
    out.extend(list("not_checked").iter().filter_map(Value::as_str).map(|s| format!("Not checked: {s}")));
    out.join("\n")
}

enum Action {
    Checks,
    Ieee,
    Suggest(String, String),
}

fn start(action: Action, app: &WordApp, ctx: &egui::Context) {
    let document = app.session.path.clone();
    let texts = paragraphs(app);
    let styled: Vec<Value> = app.session.doc.body.iter().filter_map(|b| b.as_para()).map(|p| json!({"text": p.text, "style": p.props.style})).collect();
    let ctx = ctx.clone();
    say(&ctx, "Working…".into());
    std::thread::spawn(move || {
        let result = match action {
            Action::Checks => ask("checks", &json!({"paragraphs": texts})).map(|reply| checks_text(&reply)),
            Action::Ieee => document.ok_or_else(|| "Save the document first.".to_string()).and_then(|path| {
                let body: Vec<Value> = styled.iter().map(|p| json!({"text": p["text"], "style": p["style"].as_str().unwrap_or("")})).collect();
                let bytes = post("ieee", &json!({"paragraphs": body}))?;
                new_file(&path, "ieee", &bytes).map(|name| format!("Wrote {name} (text and headings only: no tables, figures or notes)."))
            }),
            Action::Suggest(paragraph, suggestion) => document.ok_or_else(|| "Open a .docx first.".to_string()).and_then(|path| {
                let original = wordcraft_engine::aive_save::recorded(&path).ok_or("Close the file and open it again first.")?;
                let hex: String = original.iter().map(|b| format!("{b:02x}")).collect();
                let bytes = post("suggest", &json!({"original_hex": hex, "paragraph": paragraph, "suggestion": suggestion}))?;
                new_file(&path, "suggestion", &bytes).map(|name| format!("Wrote {name} with a tracked change by AIVE. Your file is unchanged."))
            }),
        };
        say(&ctx, result.unwrap_or_else(|why| why));
    });
}

fn refresh(app: &WordApp, ctx: &egui::Context) {
    let now = paragraphs(app);
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = guard.get_or_insert_with(State::default);
    if state.asked.is_none() || state.document != app.session.path {
        *state = State { document: app.session.path.clone(), opened: now.clone(), ..State::default() };
    }
    let due = state.asked.is_none_or(|at| at.elapsed() >= AGAIN);
    // Ask again when the text changed, and while AIVE was unreachable.
    if state.waiting || !due || (state.sent == now && matches!(state.answer, Some(Ok(_)))) {
        return;
    }
    state.asked = Some(Instant::now());
    state.waiting = true;
    state.sent = now.clone();
    let body = json!({"paragraphs": now, "opened": state.opened});
    let document = state.document.clone();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let answer = ask("check", &body);
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(state) = guard.as_mut()
            && state.document == document
        {
            state.waiting = false;
            state.answer = Some(answer);
        }
        ctx.request_repaint();
    });
}

/// One paragraph's lines: Claim Lock first, then the library verdicts.
fn lines(found: &Value, compared: bool) -> Vec<String> {
    let mut out = Vec::new();
    let drift = found["claim_lock"].as_array().map(Vec::as_slice).unwrap_or_default();
    if !compared {
        out.push("Claim Lock: not compared".to_string());
    } else if drift.is_empty() {
        out.push("Claim Lock: no change found".to_string());
    } else {
        out.extend(drift.iter().filter_map(Value::as_str).map(|m| format!("Claim Lock: {m}")));
    }
    let evidence = found["evidence"].as_array().map(Vec::as_slice).unwrap_or_default();
    if evidence.is_empty() {
        out.push("Evidence: no claim listed in AIVE".to_string());
    }
    out.extend(evidence.iter().map(|e| format!("Evidence (claim {}): {}", e["claim"], e["status"].as_str().unwrap_or("?"))));
    out
}

pub(crate) fn show(app: &WordApp, ui: &mut Ui) {
    refresh(app, ui.ctx());
    ui.ctx().request_repaint_after(AGAIN);
    let mut action = None;
    egui::Panel::right("aive-panel").resizable(true).default_size(260.0).show_inside(ui, |ui| {
        ui.heading("AIVE");
        ui.label("Save keeps your file as it was apart from the words you retype. Export writes a copy that may lose formatting.");
        ui.horizontal(|ui| {
            if ui.button("Run checks").clicked() {
                action = Some(Action::Checks);
            }
            if ui.button("Export as IEEE").clicked() {
                action = Some(Action::Ieee);
            }
        });
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(state) = guard.as_mut() else { return };
        if !state.message.is_empty() {
            ui.label(state.message.clone());
        }
        if let Some((number, original, suggested)) = &mut state.draft {
            ui.separator();
            ui.label(format!("Suggestion for paragraph {number}"));
            ui.text_edit_multiline(suggested);
            let (send, cancel) = ui.horizontal(|ui| (ui.button("Write tracked copy").clicked(), ui.button("Cancel").clicked())).inner;
            if send {
                action = Some(Action::Suggest(original.clone(), suggested.clone()));
            }
            if send || cancel {
                state.draft = None;
            }
        }
        let mut chosen = None;
        match &state.answer {
            None => {
                ui.label("Asking AIVE…");
            }
            Some(Err(_)) => {
                ui.label(RichText::new("AIVE offline").color(Color32::from_rgb(180, 90, 0)));
                ui.label("The editor works as usual. Start AIVE to see checks.");
            }
            Some(Ok(reply)) => {
                let compared = reply["claim_lock_compared"].as_bool() == Some(true);
                let found = reply["paragraphs"].as_array().map(Vec::as_slice).unwrap_or_default();
                ui.label("Body paragraphs only (tables, notes and headers are not checked).");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, (text, item)) in state.sent.iter().zip(found).enumerate().filter(|(_, (t, _))| !t.trim().is_empty()) {
                        ui.separator();
                        let start: String = text.chars().take(60).collect();
                        ui.label(RichText::new(format!("{}. {start}", i + 1)).strong());
                        for line in lines(item, compared) {
                            ui.label(line);
                        }
                        if ui.small_button("Suggest as tracked change").clicked() {
                            chosen = Some((i + 1, text.clone(), text.clone()));
                        }
                    }
                });
            }
        }
        if chosen.is_some() {
            state.draft = chosen;
        }
    });
    // after the lock is released: starting an action takes it again
    if let Some(action) = action {
        start(action, app, ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_never_replaces_a_file() {
        let dir = std::env::temp_dir().join(format!("aive-panel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let document = dir.join("made-up.docx");
        assert_eq!(new_file(&document, "ieee", b"one").unwrap(), "made-up-ieee-1.docx");
        assert_eq!(new_file(&document, "ieee", b"two").unwrap(), "made-up-ieee-2.docx");
        assert_eq!(std::fs::read(dir.join("made-up-ieee-1.docx")).unwrap(), b"one");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lines_say_what_was_and_was_not_checked() {
        let found = json!({"claim_lock": ["certainty raised"], "evidence": [{"claim": 3, "status": "Supported"}]});
        assert_eq!(lines(&found, true), ["Claim Lock: certainty raised", "Evidence (claim 3): Supported"]);
        assert_eq!(lines(&json!({}), false), ["Claim Lock: not compared", "Evidence: no claim listed in AIVE"]);
    }
}
