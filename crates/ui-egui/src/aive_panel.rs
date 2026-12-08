//! AIVE patch 006: a read-only side panel. It sends the body's paragraph text to the AIVE app on this machine and shows
//! what AIVE knows about each. It takes `&WordApp`, so it cannot change the document. Only 127.0.0.1 is called.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use egui::{Color32, RichText, Ui};
use serde_json::{Value, json};

use crate::WordApp;

const URL: &str = "http://127.0.0.1:8000/api/editor/check";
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
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn paragraphs(app: &WordApp) -> Vec<String> {
    app.session.doc.body.iter().filter_map(|b| b.as_para()).map(|p| p.text.clone()).collect()
}

pub(crate) fn ask(body: &Value) -> Result<Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).proxy(None).build().into();
    let reply = agent.post(URL).header("content-type", "application/json").send(body.to_string()).map_err(|e| e.to_string())?;
    let text = reply.into_body().read_to_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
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
        let answer = ask(&body);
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
    egui::Panel::right("aive-panel").resizable(true).default_size(260.0).show_inside(ui, |ui| {
        ui.heading("AIVE");
        ui.label("Save keeps your file as it was apart from the words you retype. Export writes a copy that may lose formatting.");
        let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(state) = guard.as_ref() else { return };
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
                    }
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_say_what_was_and_was_not_checked() {
        let found = json!({"claim_lock": ["certainty raised"], "evidence": [{"claim": 3, "status": "Supported"}]});
        assert_eq!(lines(&found, true), ["Claim Lock: certainty raised", "Evidence (claim 3): Supported"]);
        assert_eq!(lines(&json!({}), false), ["Claim Lock: not compared", "Evidence: no claim listed in AIVE"]);
    }
}
