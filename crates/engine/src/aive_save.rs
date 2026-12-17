//! AIVE patch 007: Safe save. A .docx is never rewritten by this program's writer. The document is compared with the file exactly as it was
//! opened; only text typed inside existing paragraphs is accepted, and AIVE's DOCX patcher (on this machine) writes those words
//! into the original package, leaving every other byte as it was. Anything else is refused by name.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::json;
use wordcraft_doc::para::Paragraph;
use wordcraft_doc::{Block, CharProps, Document};

use crate::Session;

const URL: &str = "http://127.0.0.1:8000/api/editor/save";
pub const EXPORT: &str = "Use File \u{203a} Export for a copy instead (may lose formatting).";

fn props_at(p: &Paragraph, byte: usize) -> Option<&CharProps> {
    let mut end = 0;
    p.runs
        .iter()
        .find(|r| {
            end += r.len;
            byte < end
        })
        .map(|r| &r.props)
}

/// Did the formatting of the text that was not retyped (the common start and end) stay as it was?
fn same_formatting(old: &Paragraph, new: &Paragraph) -> bool {
    let start = old.text.char_indices().zip(new.text.chars()).take_while(|((_, a), b)| a == b);
    if !start.clone().all(|((i, _), _)| props_at(old, i) == props_at(new, i)) {
        return false;
    }
    let prefix = start.map(|((_, c), _)| c.len_utf8()).sum::<usize>();
    let mut back = 0;
    for (a, b) in old.text.chars().rev().zip(new.text.chars().rev()) {
        back += a.len_utf8();
        if a != b || back + prefix > old.text.len().min(new.text.len()) {
            break;
        }
        if props_at(old, old.text.len() - back) != props_at(new, new.text.len() - back) {
            return false;
        }
    }
    // and no formatting appeared that the paragraph did not have
    new.runs.iter().all(|r| old.runs.iter().any(|o| o.props == r.props))
}

/// The body's paragraph texts before and after, or the reason this change cannot be saved safely.
pub fn changes(original: &Document, now: &Document) -> Result<(Vec<String>, Vec<String>), String> {
    if original.body.len() != now.body.len() {
        return Err("paragraphs or tables were inserted or deleted".into());
    }
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for (n, (a, b)) in original.body.iter().zip(now.body.iter()).enumerate() {
        match (a.as_ref(), b.as_ref()) {
            (Block::Para(a), Block::Para(b)) => {
                let mut same = b.clone();
                same.rev = a.rev;
                if a.text != b.text {
                    if !same_formatting(a, b) {
                        return Err(format!("formatting was changed in paragraph {}", n + 1));
                    }
                    same.text = a.text.clone();
                    same.runs = a.runs.clone();
                }
                if same != *a {
                    return Err(format!("formatting or an object was changed in paragraph {}", n + 1));
                }
                before.push(a.text.clone());
                after.push(b.text.clone());
            }
            (Block::Table(a), Block::Table(b)) if a == b => {}
            _ => return Err(format!("a table was changed (block {})", n + 1)),
        }
    }
    let mut rest = now.clone();
    rest.body = original.body.clone();
    rest.core = original.core.clone();
    rest.settings.zoom = original.settings.zoom;
    if rest != *original {
        return Err("something outside the body text was changed (styles, headers, page setup, comments or notes)".into());
    }
    Ok((before, after))
}

fn patched(original: &[u8], before: &[String], after: &[String]) -> Result<Vec<u8>, String> {
    let mut hex = String::with_capacity(original.len() * 2);
    for byte in original {
        let _ = std::fmt::Write::write_fmt(&mut hex, format_args!("{byte:02x}"));
    }
    let body = json!({"original_hex": hex, "opened": before, "paragraphs": after}).to_string();
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(60))).proxy(None).http_status_as_error(false).build().into();
    let reply = agent
        .post(URL)
        .header("content-type", "application/json")
        .send(body)
        .map_err(|_| "AIVE is not running, so nothing was saved. Start AIVE and save again.".to_string())?;
    let ok = reply.status().as_u16() == 200;
    let mut out = Vec::new();
    reply.into_body().into_reader().take(100 << 20).read_to_end(&mut out).map_err(|e| e.to_string())?;
    if ok {
        return Ok(out);
    }
    let detail = serde_json::from_slice::<serde_json::Value>(&out).ok().and_then(|v| v["detail"].as_str().map(str::to_string));
    Err(detail.unwrap_or_else(|| "AIVE refused the change.".into()))
}

/// Each open .docx exactly as it was opened (or last saved here): what is patched, and what the file on disk must still be.
static OPENED: Mutex<Option<HashMap<PathBuf, Arc<Vec<u8>>>>> = Mutex::new(None);

const BACKUPS: usize = 10;

fn temporary(target: &Path) -> PathBuf {
    target.with_extension("docx.aive-saving")
}

/// Called for each file opened: keeps its bytes and removes what an interrupted save of it left behind.
pub fn remember(path: &Path, bytes: Vec<u8>) {
    let _ = std::fs::remove_file(temporary(path));
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(path.to_path_buf(), Arc::new(bytes));
}

pub fn recorded(path: &Path) -> Option<Arc<Vec<u8>>> {
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(path).cloned()
}

/// Written and flushed to the disk itself, not only to the system's cache.
fn write_through(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// The new version of one document in the backup folder; only its newest [`BACKUPS`] stay.
/// A copy of the file as it is now goes to the backup folder; used before Save replaces a non-.docx file.
pub fn back_up_file(target: &Path) -> Result<(), String> {
    back_up(target, &std::fs::read(target).map_err(|e| format!("Not saved: the backup failed: {e}"))?)
}

fn back_up(target: &Path, previous: &[u8]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Not saved: the backup failed: {e}");
    let folder = backups().ok_or("Not saved: no folder for the backup.")?;
    std::fs::create_dir_all(&folder).map_err(fail)?;
    let prefix = backup_prefix(target);
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    write_through(&folder.join(format!("{prefix}{when:024}.docx")), previous).map_err(fail)?;
    let mut mine: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map_err(fail)?
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(&prefix)))
        .collect();
    mine.sort();
    for old in mine.iter().take(mine.len().saturating_sub(BACKUPS)) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

/// The start of every backup name of `target`. The name carries the whole path's fingerprint (FNV-1a), so two files
/// called alike keep their own ten.
fn backup_prefix(target: &Path) -> String {
    let print = target.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("{}-{print:016x}-", target.file_stem().unwrap_or_default().to_string_lossy())
}

/// The backups of `target` kept by Save, oldest first: each file and the time it was kept (nanoseconds since 1970).
pub fn versions(target: &Path) -> Vec<(PathBuf, u128)> {
    let prefix = backup_prefix(target);
    let Some(folder) = backups() else { return Vec::new() };
    let mut out: Vec<(PathBuf, u128)> = std::fs::read_dir(folder)
        .map(|d| d.flatten().map(|f| f.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?;
            let when = name.strip_prefix(&prefix)?.strip_suffix(".docx")?.parse().ok()?;
            Some((p.clone(), when))
        })
        .collect();
    out.sort_by_key(|(_, when)| *when);
    out
}

fn backups() -> Option<PathBuf> {
    std::env::var_os("AIVE_BACKUPS").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".aive/editor-backups")))
}

fn changed_outside(target: &Path) -> String {
    format!(
        "Not saved: {} was changed outside AIVE Editor since it was opened. Nothing was written, so that change is intact. Use Save As with a new name to keep your version as a copy.",
        target.file_name().unwrap_or_default().to_string_lossy()
    )
}

/// The previous version goes to the backup folder, then the new bytes to a temporary file beside the target, which is read back,
/// checked by `good`, and renamed over the target. A stop anywhere before the rename leaves the target as it was.
pub fn replace(target: &Path, bytes: &[u8], expected: Option<&[u8]>, good: impl Fn(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("Not saved: {e}");
    let previous = match std::fs::read(target) {
        Ok(found) => Some(found),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(fail(e)),
    };
    if expected.is_some_and(|want| previous.as_deref() != Some(want)) {
        return Err(changed_outside(target));
    }
    if let Some(previous) = &previous {
        back_up(target, previous)?;
    }
    let temporary = temporary(target);
    let written = write_through(&temporary, bytes)
        .map_err(fail)
        .and_then(|()| good(&std::fs::read(&temporary).map_err(fail)?))
        .and_then(|()| if std::fs::read(target).ok() == previous { Ok(()) } else { Err(changed_outside(target)) })
        .and_then(|()| std::fs::rename(&temporary, target).map_err(fail));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
        return written;
    }
    // The folder too, so the rename itself survives a power cut. The new file is already in place if this fails.
    let folder = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::File::open(folder)
        .and_then(|f| f.sync_all())
        .map_err(|e| format!("Saved, but the folder could not be flushed to disk ({e}): do not cut the power yet."))
}

/// Write the session's document to `target` by patching its own file as opened. Nothing is written unless every change can be.
pub fn save(s: &Session, target: &Path) -> Result<(), String> {
    let is_docx = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("docx"));
    let source =
        s.path.as_deref().filter(|p| is_docx(p) && is_docx(target)).ok_or_else(|| format!("Safe save works on an existing .docx only. {EXPORT}"))?;
    if s.password.is_some() {
        return Err(format!("Safe save does not handle password-protected files. {EXPORT}"));
    }
    let opened = recorded(source).ok_or("Not saved: this file was not recorded when it was opened. Close it, open it again and save.")?;
    if target == source && std::fs::read(target).ok().as_deref() != Some(opened.as_slice()) {
        return Err(changed_outside(target));
    }
    let name = source.to_string_lossy().into_owned();
    let read = |bytes: &[u8]| crate::io::open_bytes_in(&name, bytes, None, &s.region()).map(|(doc, _)| doc);
    let (before, after) = changes(&read(&opened)?, &s.doc)
        .map_err(|why| format!("Not saved: {why}. Safe save handles text edits inside existing paragraphs only. {EXPORT}"))?;
    let out = if before == after { opened.to_vec() } else { patched(&opened, &before, &after).map_err(|why| format!("Not saved: {why}"))? };
    let good = |written: &[u8]| match read(written).and_then(|doc| changes(&doc, &s.doc)) {
        Ok((a, b)) if a == b => Ok(()),
        _ => Err("Not saved: the new file did not read back as the document on screen.".to_string()),
    };
    replace(target, &out, (target == source).then_some(opened.as_slice()), good)?;
    remember(target, out);
    Ok(())
}
