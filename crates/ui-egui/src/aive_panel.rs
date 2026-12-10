//! AIVE patch 006 (reshaped in the redesign): the AIVE side panel. It sends the body's paragraph text to the AIVE app on
//! this machine and shows what AIVE knows: Check (a card per paragraph), Evidence (library passages for one paragraph),
//! Suggestions (a tracked change, written to a copy) and Versions (Safe save's backups). `show` takes `&WordApp`, so it
//! cannot change the document; its actions read, or write a NEW file beside the document. Only 127.0.0.1 is called;
//! "Start AIVE" asks the starter socket that `aive-editor.sh --with-aive` opens outside the sandbox.

use std::io::{BufRead as _, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Props as _, Show as _};
use craft::ui::runtime::env::Env;
use craft::ui::style::rgba_color;
use egui::{Color32, Pos2, RichText, Sense, Stroke, Ui};
use serde_json::{Value, json};

use crate::WordApp;

const HOST: &str = "http://127.0.0.1:8000";
const AGAIN: Duration = Duration::from_secs(3);
/// How long the panel says "Starting" after Start AIVE before it reports AIVE offline again.
const START_WAIT: Duration = Duration::from_secs(90);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Check,
    Evidence,
    Suggestions,
    Versions,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Check, Tab::Evidence, Tab::Suggestions, Tab::Versions];
    fn code(self) -> &'static str {
        match self {
            Tab::Check => "check",
            Tab::Evidence => "evidence",
            Tab::Suggestions => "suggestions",
            Tab::Versions => "versions",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Tab::Check => "Check",
            Tab::Evidence => "Evidence",
            Tab::Suggestions => "Suggestions",
            Tab::Versions => "Versions",
        }
    }
}

/// A suggestion being written: the paragraph's number (from 1), its text and the suggested text.
struct Draft {
    number: usize,
    original: String,
    suggested: String,
}

#[derive(Default)]
struct State {
    document: Option<PathBuf>,
    /// The paragraphs as first seen for this document: what Claim Lock compares with.
    opened: Vec<String>,
    sent: Vec<String>,
    /// The body block index of each sent paragraph, for jumping to it.
    places: Vec<usize>,
    asked: Option<Instant>,
    waiting: bool,
    /// `None` until the first answer; `Err` (the reason) while AIVE can't be reached.
    answer: Option<Result<Value, String>>,
    /// What the last action said.
    message: String,
    tab: Tab,
    hidden: bool,
    /// The paragraph chosen on a card (index into `sent`).
    selected: Option<usize>,
    starting: Option<Instant>,
    /// Evidence for one paragraph: its index and text when asked, and the claims with their passages.
    evidence: Option<(usize, String, Option<Result<Vec<Value>, String>>)>,
    draft: Option<Draft>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The body's paragraphs: (block index, text).
fn paragraphs(app: &WordApp) -> Vec<(usize, String)> {
    app.session.doc.body.iter().enumerate().filter_map(|(i, b)| b.as_para().map(|p| (i, p.text.clone()))).collect()
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).proxy(None).http_status_as_error(false).build().into()
}

/// Why AIVE could not be reached, in words.
fn unreachable(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Io(io) if io.kind() == std::io::ErrorKind::ConnectionRefused => "nothing answers at 127.0.0.1:8000".into(),
        ureq::Error::Timeout(_) => "AIVE did not answer in time".into(),
        other => format!("not reachable ({other})"),
    }
}

fn reply_bytes(reply: ureq::http::Response<ureq::Body>) -> Result<Vec<u8>, String> {
    let ok = reply.status().as_u16() == 200;
    let mut out = Vec::new();
    reply.into_body().into_reader().take(100 << 20).read_to_end(&mut out).map_err(|e| e.to_string())?;
    if ok {
        return Ok(out);
    }
    Err(serde_json::from_slice::<Value>(&out).ok().and_then(|v| v["detail"].as_str().map(str::to_string)).unwrap_or_else(|| "AIVE refused.".into()))
}

/// POST to `/api/editor/<what>`: the reply's bytes, or what to tell the person.
fn post(what: &str, body: &Value) -> Result<Vec<u8>, String> {
    let reply = agent()
        .post(format!("{HOST}/api/editor/{what}"))
        .header("content-type", "application/json")
        .send(body.to_string())
        .map_err(|e| format!("AIVE offline: {}", unreachable(&e)))?;
    reply_bytes(reply)
}

fn ask(what: &str, body: &Value) -> Result<Value, String> {
    serde_json::from_slice(&post(what, body)?).map_err(|e| e.to_string())
}

fn get(path: &str) -> Result<Value, String> {
    let reply = agent().get(format!("{HOST}{path}")).call().map_err(|e| format!("AIVE offline: {}", unreachable(&e)))?;
    serde_json::from_slice(&reply_bytes(reply)?).map_err(|e| e.to_string())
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
    if let Some(state) = lock().as_mut() {
        state.message = message;
    }
    ctx.request_repaint();
}

fn checks_text(reply: &Value) -> String {
    let list = |key: &str| reply[key].as_array().cloned().unwrap_or_default();
    let mut out = vec![format!("{} quotation(s), {} library source(s) searched", list("quotations").len(), reply["sources_searched"])];
    out.extend(
        list("quotations")
            .iter()
            .map(|q| format!("Paragraph {}: quotation {}", q["paragraph"], q["status"].as_str().unwrap_or("?").replace('_', " "))),
    );
    out.push(format!("{} reference(s) read", list("references").len()));
    out.extend(list("not_checked").iter().filter_map(Value::as_str).map(|s| format!("Not checked: {s}")));
    out.join("\n")
}

/// The panel's connection to AIVE, as the pill and the status bar show it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Status {
    Connected,
    Starting(String),
    Offline(String),
}

impl Status {
    pub(crate) fn word(&self) -> &'static str {
        match self {
            Status::Connected => "Connected",
            Status::Starting(_) => "Starting",
            Status::Offline(_) => "Offline",
        }
    }
}

fn status_of(state: &State) -> Status {
    match &state.answer {
        Some(Ok(_)) => Status::Connected,
        _ if state.starting.is_some_and(|t| t.elapsed() < START_WAIT) => Status::Starting("AIVE is starting".into()),
        None => Status::Starting("contacting AIVE at 127.0.0.1:8000".into()),
        Some(Err(why)) => Status::Offline(why.strip_prefix("AIVE offline: ").unwrap_or(why).to_string()),
    }
}

/// The status line for the status bar: "AIVE: Connected", "AIVE: Offline", "AIVE: Starting".
pub(crate) fn status_text() -> String {
    let guard = lock();
    let status = guard.as_ref().map_or(Status::Starting(String::new()), status_of);
    format!("AIVE: {}", status.word())
}

/// Asks the starter outside the sandbox (`AIVE_STARTER`, a Unix socket that `aive-editor.sh --with-aive` opens) to start
/// AIVE. Its one-line answer is returned.
#[cfg(unix)]
fn start_aive() -> Result<String, String> {
    let path = std::env::var_os("AIVE_STARTER")
        .ok_or("This window cannot start AIVE: open AIVE Editor with aive-editor.sh --with-aive, or start AIVE with its run.sh.")?;
    let mut socket = std::os::unix::net::UnixStream::connect(&path).map_err(|e| format!("The AIVE starter is not running ({e})."))?;
    socket.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    socket.write_all(b"start\n").map_err(|e| e.to_string())?;
    let mut line = String::new();
    std::io::BufReader::new(socket).read_line(&mut line).map_err(|e| format!("The AIVE starter did not answer ({e})."))?;
    Ok(line.trim().to_string())
}

#[cfg(not(unix))]
fn start_aive() -> Result<String, String> {
    Err("Start AIVE with its run.sh.".into())
}

enum Action {
    Checks,
    Ieee,
    Suggest(String, String),
    Start,
    Reconnect,
    Copy(PathBuf),
}

fn start(action: Action, app: &WordApp, ctx: &egui::Context) {
    let document = app.session.path.clone();
    let texts: Vec<String> = paragraphs(app).into_iter().map(|(_, t)| t).collect();
    let styled: Vec<Value> =
        app.session.doc.body.iter().filter_map(|b| b.as_para()).map(|p| json!({"text": p.text, "style": p.props.style})).collect();
    let ctx = ctx.clone();
    match action {
        Action::Reconnect => {
            if let Some(state) = lock().as_mut() {
                state.asked = None;
                state.waiting = false;
                state.message.clear();
            }
            ctx.request_repaint();
            return;
        }
        Action::Start => {
            if let Some(state) = lock().as_mut() {
                state.starting = Some(Instant::now());
            }
        }
        _ => {}
    }
    say(&ctx, "Working…".into());
    std::thread::spawn(move || {
        let result = match action {
            Action::Reconnect => Ok(String::new()),
            Action::Start => start_aive().inspect_err(|_| {
                // A start that never began is not "Starting".
                if let Some(state) = lock().as_mut() {
                    state.starting = None;
                }
            }),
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
            Action::Copy(version) => document.ok_or_else(|| "Open a .docx first.".to_string()).and_then(|path| {
                let bytes = std::fs::read(&version).map_err(|e| e.to_string())?;
                new_file(&path, "version", &bytes).map(|name| format!("Wrote {name} from that save. Your file is unchanged."))
            }),
        };
        say(&ctx, result.unwrap_or_else(|why| why));
    });
}

/// The panel's command (`ui.aive`): `{"tab": "check"|"evidence"|"suggestions"|"versions"}` shows the panel on that tab,
/// `{"show": bool}` shows or hides it, `{"action": "start"|"reconnect"|"checks"|"ieee"|"accept"}` runs one of its actions, and
/// `{"suggest": text}` drafts a suggestion for the caret's paragraph (Accept in the panel writes it as a tracked copy).
pub(crate) fn command(app: &WordApp, p: &Value) -> Result<Value, String> {
    let action = match p.get("action").and_then(Value::as_str) {
        None => None,
        Some("start") => Some(Action::Start),
        Some("reconnect") => Some(Action::Reconnect),
        Some("checks") => Some(Action::Checks),
        Some("ieee") => Some(Action::Ieee),
        Some("accept") => {
            let draft = lock().as_mut().and_then(|s| s.draft.take()).ok_or("There is no suggestion to accept.")?;
            Some(Action::Suggest(draft.original, draft.suggested))
        }
        Some(other) => return Err(format!("unknown action `{other}`")),
    };
    let tab = match p.get("tab").and_then(Value::as_str) {
        None => None,
        Some(code) => Some(Tab::ALL.into_iter().find(|t| t.code() == code).ok_or_else(|| format!("unknown tab `{code}`"))?),
    };
    let out = {
        let mut guard = lock();
        let state = guard.get_or_insert_with(State::default);
        if let Some(tab) = tab {
            state.tab = tab;
            state.hidden = false;
        }
        if let Some(show) = p.get("show").and_then(Value::as_bool) {
            state.hidden = !show;
        }
        if let Some(text) = p.get("suggest").and_then(Value::as_str) {
            // A suggestion for the paragraph the caret is in, as "Write a suggestion" starts one.
            let block = app.session.sel.focus.path.0.first().map(|&b| b as usize);
            let at = block.and_then(|b| state.places.iter().position(|&p| p == b)).ok_or("Put the cursor in a body paragraph first.")?;
            let original = state.sent.get(at).cloned().ok_or("AIVE has not read this paragraph yet.")?;
            state.draft = Some(Draft { number: at + 1, original, suggested: text.to_string() });
            state.tab = Tab::Suggestions;
            state.hidden = false;
        }
        json!({"shown": !state.hidden, "tab": state.tab.code(), "status": status_of(state).word()})
    };
    if let (Some(action), Some(ctx)) = (action, app.ctx.as_ref()) {
        start(action, app, ctx);
    }
    Ok(out)
}

fn refresh(app: &WordApp, ctx: &egui::Context) {
    let found = paragraphs(app);
    let now: Vec<String> = found.iter().map(|(_, t)| t.clone()).collect();
    let mut guard = lock();
    let state = guard.get_or_insert_with(State::default);
    if state.document != app.session.path || state.opened.is_empty() && state.asked.is_none() {
        let (tab, hidden) = (state.tab, state.hidden);
        *state = State { document: app.session.path.clone(), opened: now.clone(), tab, hidden, ..State::default() };
    }
    state.places = found.into_iter().map(|(i, _)| i).collect();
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
        let mut guard = lock();
        if let Some(state) = guard.as_mut()
            && state.document == document
        {
            state.waiting = false;
            if answer.is_ok() && state.starting.take().is_some() {
                state.message.clear(); // "Starting AIVE…" is over once it answers
            }
            state.answer = Some(answer);
        }
        ctx.request_repaint();
    });
}

/// A verdict as the panel shows it: a word, a shape and a colour (never the colour alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Changed,
    Contradicted,
    NoSupport,
    Recheck,
    Partly,
    Undetermined,
    NotChecked,
    Supported,
    NoClaim,
}

#[derive(Clone, Copy)]
enum Shape {
    Filled,
    Half,
    Cross,
    Square,
    Triangle,
    Diamond,
    Hollow,
    Dash,
}

#[derive(Clone, Copy)]
enum Ink {
    Good,
    Warn,
    Bad,
    Muted,
    Faint,
}

impl Verdict {
    fn of_status(status: &str) -> Verdict {
        match status {
            "Supported" => Verdict::Supported,
            "Partly supported" => Verdict::Partly,
            "Contradicted" => Verdict::Contradicted,
            "Re-check needed" => Verdict::Recheck,
            "Cannot determine" => Verdict::Undetermined,
            s if s.starts_with("No support found") => Verdict::NoSupport,
            _ => Verdict::NotChecked,
        }
    }
    fn word(self) -> &'static str {
        match self {
            Verdict::Changed => "Wording changed",
            Verdict::Contradicted => "Contradicted",
            Verdict::NoSupport => "No support found",
            Verdict::Recheck => "Re-check needed",
            Verdict::Partly => "Partly supported",
            Verdict::Undetermined => "Cannot determine",
            Verdict::NotChecked => "Not yet checked",
            Verdict::Supported => "Supported",
            Verdict::NoClaim => "No claim in library",
        }
    }
    fn look(self) -> (Shape, Ink) {
        match self {
            Verdict::Changed | Verdict::Recheck => (Shape::Triangle, Ink::Warn),
            Verdict::Contradicted => (Shape::Cross, Ink::Bad),
            Verdict::NoSupport => (Shape::Square, Ink::Warn),
            Verdict::Partly => (Shape::Half, Ink::Warn),
            Verdict::Undetermined => (Shape::Diamond, Ink::Muted),
            Verdict::NotChecked => (Shape::Hollow, Ink::Muted),
            Verdict::Supported => (Shape::Filled, Ink::Good),
            Verdict::NoClaim => (Shape::Dash, Ink::Faint),
        }
    }
}

/// One paragraph's verdict (the one most in need of attention, in the enum's order) and its detail lines: Claim Lock
/// first, then each library claim's verdict.
fn verdict(found: &Value, compared: bool) -> (Verdict, Vec<String>) {
    let drift = found["claim_lock"].as_array().map(Vec::as_slice).unwrap_or_default();
    let evidence = found["evidence"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut lines = Vec::new();
    if !compared {
        lines.push("Claim Lock: not compared".to_string());
    }
    lines.extend(drift.iter().filter_map(Value::as_str).map(|m| format!("Claim Lock: {m}")));
    lines.extend(evidence.iter().map(|e| format!("Claim {}: {}", e["claim"], e["status"].as_str().unwrap_or("?"))));
    let mut all: Vec<Verdict> = evidence.iter().map(|e| Verdict::of_status(e["status"].as_str().unwrap_or(""))).collect();
    if !drift.is_empty() {
        all.push(Verdict::Changed);
    }
    let worst = all.into_iter().min_by_key(|v| *v as u8).unwrap_or(Verdict::NoClaim);
    (worst, lines)
}

fn ink(ui: &Ui, ink: Ink) -> Color32 {
    let c = &Env::of(ui).tokens.color;
    rgba_color(match ink {
        Ink::Good => c.status.good.fg,
        Ink::Warn => c.status.warn.fg,
        Ink::Bad => c.status.bad.fg,
        Ink::Muted => c.text.muted,
        Ink::Faint => c.text.faint,
    })
}

/// The verdict's shape, 12 points square.
fn mark(ui: &mut Ui, v: Verdict) {
    let (shape, which) = v.look();
    let color = ink(ui, which);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = 5.0;
    let line = Stroke::new(1.6, color);
    match shape {
        Shape::Filled => {
            let _ = p.circle_filled(c, r, color);
        }
        Shape::Hollow => {
            let _ = p.circle_stroke(c, r - 0.5, line);
        }
        Shape::Half => {
            let _ = p.circle_stroke(c, r - 0.5, line);
            let half: Vec<Pos2> =
                (0..=16).map(|i| std::f32::consts::PI * (0.5 + i as f32 / 16.0)).map(|a| c + egui::vec2(a.cos(), a.sin()) * (r - 0.5)).collect();
            let _ = p.add(egui::Shape::convex_polygon(half, color, Stroke::NONE));
        }
        Shape::Cross => {
            let _ = p.line_segment([c + egui::vec2(-r, -r), c + egui::vec2(r, r)], line);
            let _ = p.line_segment([c + egui::vec2(-r, r), c + egui::vec2(r, -r)], line);
        }
        Shape::Square => {
            let _ = p.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(2.0 * r - 1.0, 2.0 * r - 1.0)), 1.0, line, egui::StrokeKind::Inside);
        }
        Shape::Triangle => {
            let pts = vec![c + egui::vec2(0.0, -r), c + egui::vec2(r, r * 0.8), c + egui::vec2(-r, r * 0.8)];
            let _ = p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Shape::Diamond => {
            let pts = vec![c + egui::vec2(0.0, -r), c + egui::vec2(r, 0.0), c + egui::vec2(0.0, r), c + egui::vec2(-r, 0.0)];
            let _ = p.add(egui::Shape::closed_line(pts, line));
        }
        Shape::Dash => {
            let _ = p.line_segment([c + egui::vec2(-r, 0.0), c + egui::vec2(r, 0.0)], line);
        }
    }
}

/// The verdict as a word with its shape, in its colour.
fn verdict_label(ui: &mut Ui, v: Verdict) {
    let color = ink(ui, v.look().1);
    ui.horizontal(|ui| {
        mark(ui, v);
        ui.label(RichText::new(v.word()).color(color).strong());
    });
}

/// A focus ring the theme names (`line.focus`), around a widget that has the keyboard.
fn focus_ring(ui: &Ui, response: &egui::Response) {
    if response.has_focus() {
        let color = rgba_color(Env::of(ui).tokens.color.line.focus);
        ui.painter().rect_stroke(response.rect.expand(2.0), 6.0, Stroke::new(2.0, color), egui::StrokeKind::Outside);
    }
}

fn button(ui: &mut Ui, text: &str) -> bool {
    let r = ui.button(text);
    focus_ring(ui, &r);
    r.clicked()
}

/// The status pill: shape, word and reason; Start AIVE and Reconnect while AIVE is not connected.
fn pill(ui: &mut Ui, status: &Status, action: &mut Option<Action>) {
    let (v, reason) = match status {
        Status::Connected => (Verdict::Supported, String::new()),
        Status::Starting(why) => (Verdict::Undetermined, why.clone()),
        Status::Offline(why) => (Verdict::Contradicted, why.clone()),
    };
    let color = ink(ui, v.look().1);
    let tokens = &Env::of(ui).tokens.color;
    egui::Frame::new().stroke(Stroke::new(1.0, rgba_color(tokens.line.border))).corner_radius(12.0).inner_margin(egui::Margin::symmetric(8, 4)).show(
        ui,
        |ui| {
            ui.horizontal(|ui| {
                mark(ui, v);
                ui.label(RichText::new(status.word()).color(color).strong());
            });
        },
    );
    if !reason.is_empty() {
        ui.label(RichText::new(reason).color(rgba_color(tokens.text.muted)));
    }
    if !matches!(status, Status::Connected) {
        ui.horizontal(|ui| {
            if button(ui, "Start AIVE") {
                *action = Some(Action::Start);
            }
            if button(ui, "Reconnect") {
                *action = Some(Action::Reconnect);
            }
        });
    }
}

/// Words removed and added between `a` and `b`, in order: (text, -1 removed / 0 kept / 1 added). Word level.
fn word_diff(a: &str, b: &str) -> Vec<(String, i8)> {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let mut lcs = vec![vec![0u32; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            lcs[i][j] = if x[i] == y[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < x.len() || j < y.len() {
        if i < x.len() && j < y.len() && x[i] == y[j] {
            out.push((x[i].to_string(), 0));
            (i, j) = (i + 1, j + 1);
        } else if j < y.len() && (i == x.len() || lcs[i][j + 1] >= lcs[i + 1][j]) {
            out.push((y[j].to_string(), 1));
            j += 1;
        } else {
            out.push((x[i].to_string(), -1));
            i += 1;
        }
    }
    out
}

/// Asks the library for the passages behind each claim AIVE matched in paragraph `at`.
fn fetch_evidence(state: &mut State, at: usize, ctx: &egui::Context) {
    let text = state.sent.get(at).cloned().unwrap_or_default();
    if state.evidence.as_ref().is_some_and(|(i, t, _)| *i == at && *t == text) {
        return;
    }
    let claims: Vec<Value> = match &state.answer {
        Some(Ok(reply)) => reply["paragraphs"][at]["evidence"].as_array().cloned().unwrap_or_default(),
        _ => Vec::new(),
    };
    state.evidence = Some((at, text.clone(), None));
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let mut found = Vec::new();
        let mut result = Ok(());
        for claim in &claims {
            match get(&format!("/api/library/projects/{}", claim["project"])) {
                Ok(library) => {
                    let id = &claim["claim"];
                    if let Some(c) = library["claims"].as_array().and_then(|all| all.iter().find(|c| &c["id"] == id)) {
                        found.push(c.clone());
                    }
                }
                Err(why) => {
                    result = Err(why);
                    break;
                }
            }
        }
        let mut guard = lock();
        if let Some(state) = guard.as_mut()
            && let Some((i, t, slot)) = state.evidence.as_mut()
            && *i == at
            && *t == text
        {
            *slot = Some(result.map(|()| found));
        }
        ctx.request_repaint();
    });
}

fn check_tab(ui: &mut Ui, state: &mut State, jump: &mut Option<usize>, action: &mut Option<Action>) {
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Run quotation and reference checks") {
            *action = Some(Action::Checks);
        }
        if button(ui, "Export as IEEE (new file)") {
            *action = Some(Action::Ieee);
        }
    });
    let Some(Ok(reply)) = &state.answer else {
        ui.label("Checks appear here once AIVE is connected. The editor works as usual meanwhile.");
        return;
    };
    let compared = reply["claim_lock_compared"].as_bool() == Some(true);
    let found = reply["paragraphs"].as_array().cloned().unwrap_or_default();
    ui.label(RichText::new("Body paragraphs only: tables, notes and headers are not checked.").small());
    let mut chosen = None;
    egui::ScrollArea::vertical().id_salt("aive-check").show(ui, |ui| {
        for (i, (text, item)) in state.sent.iter().zip(&found).enumerate().filter(|(_, (t, _))| !t.trim().is_empty()) {
            let (v, lines) = verdict(item, compared);
            let start: String = text.chars().take(80).collect();
            let selected = state.selected == Some(i);
            let tokens = Env::of(ui).tokens.color;
            let frame = egui::Frame::new()
                .fill(rgba_color(if selected { tokens.state.selected } else { tokens.surface.panel }))
                .stroke(Stroke::new(1.0, rgba_color(tokens.line.border)))
                .corner_radius(8.0)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    verdict_label(ui, v);
                    ui.label(RichText::new(format!("{}. {start}", i + 1)).family(egui::FontFamily::Proportional));
                    for line in &lines {
                        ui.label(RichText::new(line).small());
                    }
                });
            let id = ui.make_persistent_id(("aive-card", i));
            let r = ui.interact(frame.response.rect, id, Sense::click());
            let name = format!("{}: paragraph {}", v.word(), i + 1);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            focus_ring(ui, &r);
            if r.clicked() {
                chosen = Some(i);
            }
            ui.add_space(8.0);
        }
    });
    if let Some(i) = chosen {
        state.selected = Some(i);
        *jump = Some(i);
    }
}

fn evidence_tab(ui: &mut Ui, state: &mut State, at: Option<usize>, ctx: &egui::Context) {
    let Some(at) = at else {
        ui.label("Choose a paragraph: click its card in Check, or put the cursor in it.");
        return;
    };
    if !matches!(state.answer, Some(Ok(_))) {
        ui.label("Evidence appears here once AIVE is connected.");
        return;
    }
    fetch_evidence(state, at, ctx);
    ui.label(RichText::new(format!("Paragraph {}", at + 1)).strong());
    match state.evidence.as_ref().and_then(|(_, _, r)| r.as_ref()) {
        None => {
            ui.label("Asking the library…");
        }
        Some(Err(why)) => {
            ui.label(why.clone());
        }
        Some(Ok(claims)) if claims.is_empty() => {
            ui.label("No claim in your AIVE library matches this paragraph's words, so there is no evidence to show.");
        }
        Some(Ok(claims)) => {
            egui::ScrollArea::vertical().id_salt("aive-evidence").show(ui, |ui| {
                for c in claims {
                    ui.separator();
                    verdict_label(ui, Verdict::of_status(c["status"].as_str().unwrap_or("")));
                    ui.label(RichText::new(format!("Claim: {}", c["text"].as_str().unwrap_or(""))).strong());
                    if let Some(note) = c["search_note"].as_str() {
                        ui.label(RichText::new(note).small());
                    }
                    let passages = c["candidate_passages"].as_array().map(Vec::as_slice).unwrap_or_default();
                    if passages.is_empty() {
                        ui.label("No passage found for this claim yet.");
                    }
                    for p in passages {
                        let chosen = p["id"] == c["verdict_passage_id"];
                        ui.label(
                            RichText::new(format!(
                                "{}, {}{}",
                                p["source"].as_str().unwrap_or("?"),
                                p["where"].as_str().unwrap_or("place unknown"),
                                if chosen { " · the passage your verdict rests on" } else { "" }
                            ))
                            .small()
                            .strong(),
                        );
                        ui.label(RichText::new(p["text"].as_str().unwrap_or("")).family(egui::FontFamily::Proportional));
                    }
                }
            });
        }
    }
}

fn suggestions_tab(ui: &mut Ui, state: &mut State, at: Option<usize>, action: &mut Option<Action>) {
    if state.draft.is_none() {
        match at.and_then(|i| state.sent.get(i).map(|t| (i, t.clone()))) {
            Some((i, text)) if !text.trim().is_empty() => {
                ui.label(format!("Paragraph {}", i + 1));
                if button(ui, "Write a suggestion for this paragraph") {
                    state.draft = Some(Draft { number: i + 1, original: text.clone(), suggested: text });
                }
            }
            _ => {
                ui.label("Choose a paragraph (its card in Check, or the cursor), then write a suggestion for it.");
            }
        }
        return;
    }
    let mut close = false;
    if let Some(d) = &mut state.draft {
        ui.label(RichText::new(format!("Suggestion for paragraph {}", d.number)).strong());
        let edit = ui.add(egui::TextEdit::multiline(&mut d.suggested).desired_rows(4).desired_width(f32::INFINITY));
        focus_ring(ui, &edit);
        ui.label(RichText::new("Preview as a tracked change: removed words struck through, added words underlined.").small());
        let tokens = Env::of(ui).tokens.color;
        let mut job = egui::text::LayoutJob::default();
        for (word, kind) in word_diff(&d.original, &d.suggested) {
            let mut f = egui::TextFormat { color: rgba_color(tokens.text.normal), ..Default::default() };
            match kind {
                -1 => {
                    f.strikethrough = Stroke::new(1.2, rgba_color(tokens.status.bad.fg));
                    f.color = rgba_color(tokens.status.bad.fg);
                }
                1 => {
                    f.underline = Stroke::new(1.2, rgba_color(tokens.status.good.fg));
                    f.color = rgba_color(tokens.status.good.fg);
                }
                _ => {}
            }
            job.append(&format!("{word} "), 0.0, f);
        }
        ui.label(job);
        ui.horizontal(|ui| {
            if button(ui, "Accept: write a tracked copy") {
                *action = Some(Action::Suggest(d.original.clone(), d.suggested.clone()));
                close = true;
            }
            if button(ui, "Dismiss") {
                close = true;
            }
        });
    }
    if close {
        state.draft = None;
    }
}

fn versions_tab(ui: &mut Ui, document: Option<&Path>, action: &mut Option<Action>) {
    let Some(path) = document else {
        ui.label("Versions are kept for a saved .docx.");
        return;
    };
    let saves = wordcraft_engine::aive_save::versions(path);
    if saves.is_empty() {
        ui.label("No earlier version yet: each Save keeps the file as it was before, here (the last 10).");
        return;
    }
    ui.label(RichText::new("The file as it was before each Save, newest first.").small());
    egui::ScrollArea::vertical().id_salt("aive-versions").show(ui, |ui| {
        for (file, nanos) in saves.iter().rev() {
            let secs = i64::try_from(nanos / 1_000_000_000).unwrap_or(0);
            let when = chrono::DateTime::from_timestamp(secs, 0)
                .map(|t| t.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "time unknown".into());
            ui.horizontal(|ui| {
                ui.label(when);
                if button(ui, "Save as a copy") {
                    *action = Some(Action::Copy(file.clone()));
                }
            });
        }
    });
}

/// The panel. Returns the body block to put the caret in when a card was clicked.
pub(crate) fn show(app: &WordApp, ui: &mut Ui) -> Option<usize> {
    refresh(app, ui.ctx());
    ui.ctx().request_repaint_after(AGAIN);
    let mut action = None;
    let mut jump = None;
    let caret = app.session.sel.focus.path.0.first().map(|&b| b as usize).filter(|_| app.session.sel.focus.story == wordcraft_doc::StoryRef::Body);
    if lock().as_ref().is_some_and(|s| s.hidden) {
        return None;
    }
    // The panel takes its look from the theme tokens, not egui's default visuals (which stay dark in the light theme).
    let tokens = Env::of(ui).tokens.color;
    let (fill, ink) = (rgba_color(tokens.surface.panel), rgba_color(tokens.text.normal));
    let frame = egui::Frame::new().fill(fill).inner_margin(8).stroke(Stroke::new(1.0, rgba_color(tokens.line.border)));
    egui::Panel::right("aive-panel").resizable(true).default_size(260.0).frame(frame).show(ui, |ui| {
        ui.style_mut().visuals = if fill.intensity() < 0.5 { egui::Visuals::dark() } else { egui::Visuals::light() };
        ui.visuals_mut().override_text_color = Some(ink);
        let mut guard = lock();
        let Some(state) = guard.as_mut() else { return };
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.heading("AIVE");
            if button(ui, "Hide") {
                state.hidden = true;
            }
        });
        pill(ui, &status_of(state), &mut action);
        ui.label(RichText::new("Save keeps everything you didn't change. Export writes a copy and names what that format loses.").small());
        if !state.message.is_empty() {
            ui.label(state.message.clone());
        }
        ui.add_space(4.0);
        // Wraps rather than widening the panel: a wider panel pushes the page and its comment cards aside.
        ui.horizontal_wrapped(|ui| {
            for tab in Tab::ALL {
                let r = ui.selectable_label(state.tab == tab, tab.label());
                focus_ring(ui, &r);
                if r.clicked() {
                    state.tab = tab;
                }
            }
        });
        ui.separator();
        let at = state.selected.or_else(|| caret.and_then(|b| state.places.iter().position(|&p| p == b)));
        match state.tab {
            Tab::Check => check_tab(ui, state, &mut jump, &mut action),
            Tab::Evidence => {
                let ctx = ui.ctx().clone();
                evidence_tab(ui, state, at, &ctx)
            }
            Tab::Suggestions => suggestions_tab(ui, state, at, &mut action),
            Tab::Versions => versions_tab(ui, state.document.as_deref(), &mut action),
        }
    });
    // after the lock is released: starting an action takes it again
    if let Some(action) = action {
        start(action, app, ui.ctx());
    }
    jump.and_then(|i| lock().as_ref().and_then(|s| s.places.get(i).copied()))
}

/// The Research tab: AIVE's own commands, each also reachable through `ui.aive`.
pub(crate) fn research_tab(row: &mut RibbonRow<'_>, _app: &mut WordApp) {
    row.group(RibbonGroup::new("research.aive", tl!("AIVE").to_string(), IconId::new("aiveCheck").into()), |ui| {
        for (label, icon, params) in [
            ("AIVE Check", "aiveCheck", json!({"tab": "check"})),
            ("Evidence", "aiveEvidence", json!({"tab": "evidence"})),
            ("Suggestions", "aiveSuggest", json!({"tab": "suggestions"})),
            ("Versions", "aiveVersions", json!({"tab": "versions"})),
        ] {
            Button::command(CommandRef::with_params("ui.aive", params))
                .label(tl!(label).to_string())
                .icon(IconId::new(icon))
                .arrangement(Arrangement::Stacked)
                .show(ui);
        }
    });
    row.group(RibbonGroup::new("research.run", tl!("Run").to_string(), IconId::new("aiveStart").into()), |ui| {
        for (label, icon, params) in [
            ("Start AIVE", "aiveStart", json!({"action": "start"})),
            ("Quotation and\nreference checks", "aiveCheck", json!({"action": "checks", "tab": "check"})),
            ("Export as\nIEEE copy", "aiveColumns", json!({"action": "ieee", "tab": "check"})),
        ] {
            Button::command(CommandRef::with_params("ui.aive", params))
                .label(tl!(label).to_string())
                .icon(IconId::new(icon))
                .arrangement(Arrangement::Stacked)
                .show(ui);
        }
    });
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
    fn a_card_shows_the_verdict_most_in_need_of_attention_and_says_what_was_not_compared() {
        let found = json!({"claim_lock": [], "evidence": [{"claim": 3, "status": "Supported"}, {"claim": 4, "status": "Contradicted"}]});
        let (v, lines) = verdict(&found, true);
        assert_eq!(v, Verdict::Contradicted);
        assert_eq!(lines, ["Claim 3: Supported", "Claim 4: Contradicted"]);
        let drifted = json!({"claim_lock": ["certainty raised"], "evidence": [{"claim": 3, "status": "Supported"}]});
        assert_eq!(verdict(&drifted, true).0, Verdict::Changed);
        let (none, lines) = verdict(&json!({}), false);
        assert_eq!(none, Verdict::NoClaim);
        assert_eq!(lines, ["Claim Lock: not compared"]);
    }

    #[test]
    fn every_verdict_has_a_word_and_a_shape_and_offline_is_never_connected() {
        for v in [
            Verdict::Changed,
            Verdict::Contradicted,
            Verdict::NoSupport,
            Verdict::Recheck,
            Verdict::Partly,
            Verdict::Undetermined,
            Verdict::NotChecked,
            Verdict::Supported,
            Verdict::NoClaim,
        ] {
            assert!(!v.word().is_empty());
        }
        let state = State { answer: Some(Err("AIVE offline: nothing answers at 127.0.0.1:8000".into())), ..State::default() };
        assert_eq!(status_of(&state), Status::Offline("nothing answers at 127.0.0.1:8000".into()));
        let starting = State { starting: Some(Instant::now()), ..state };
        assert_eq!(status_of(&starting).word(), "Starting");
    }

    #[test]
    fn the_preview_marks_removed_and_added_words() {
        let d = word_diff("results show a large effect", "results suggest a small effect");
        let removed: Vec<&str> = d.iter().filter(|(_, k)| *k == -1).map(|(w, _)| w.as_str()).collect();
        let added: Vec<&str> = d.iter().filter(|(_, k)| *k == 1).map(|(w, _)| w.as_str()).collect();
        assert_eq!((removed, added), (vec!["show", "large"], vec!["suggest", "small"]));
    }
}
