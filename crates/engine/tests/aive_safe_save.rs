//! AIVE Safe save inside the engine. A stand-in answers for AIVE on 127.0.0.1:8000 (run in a sandbox with its own network).
use std::io::{Read, Write};
use std::sync::{Arc, Mutex, mpsc};

use serde_json::json;
use wordcraft_engine::Session;

/// Where Safe save keeps backups. Never the real `~/.aive/editor-backups` (pruning would delete real backups):
/// the test refuses to run unless `AIVE_BACKUPS` is set, as aive-sandbox.sh does.
fn backup_dir() -> std::path::PathBuf {
    std::env::var_os("AIVE_BACKUPS").expect("AIVE_BACKUPS must be set (run inside aive-sandbox.sh); never use the real backup folder").into()
}

fn stand_in(reply: Arc<Mutex<Vec<u8>>>) -> mpsc::Receiver<String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:8000").expect("port 8000 free (run inside aive-sandbox.sh)");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut got = Vec::new();
            let mut buf = [0u8; 4096];
            while let Ok(n) = stream.read(&mut buf) {
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got);
                let Some(at) = text.find("\r\n\r\n") else { continue };
                let length = text
                    .lines()
                    .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                    .unwrap_or(0);
                if n == 0 || got.len() >= at + 4 + length {
                    let _ = tx.send(text[at + 4..].to_string());
                    break;
                }
            }
            let bytes = reply.lock().unwrap().clone();
            let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", bytes.len()).as_bytes());
            let _ = stream.write_all(&bytes);
        }
    });
    rx
}

#[test]
fn only_typed_text_is_saved_and_everything_else_is_refused() {
    let answer = Arc::new(Mutex::new(b"not a document".to_vec()));
    let asked = stand_in(answer.clone());
    let dir = std::env::temp_dir().join(format!("aive-safe-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("made-up.docx");
    let path = file.to_string_lossy().to_string();

    let mut writer = Session::new(wordcraft_doc::Document::default());
    writer.run("text.insert", &json!({"text": "A made-up first line.\nA made-up second line.", "paragraphs": true})).unwrap();
    writer.run("file.save", &json!({"path": path, "copy": true})).unwrap();
    let original = std::fs::read(&file).unwrap();
    assert!(writer.run("file.save", &json!({"path": path, "copy": true})).is_err(), "an export never overwrites");
    // Decision 10: a document made here has no original to protect, so Save uses the writer, and keeps doing so.
    let new = dir.join("new.docx");
    let first = writer.run("file.save", &json!({"path": new.to_string_lossy()})).expect("a new document saves");
    assert!(first.get("safeSave").is_none(), "the writer, not Safe save: {first}");
    writer.run("format.bold", &json!({"value": true})).unwrap();
    writer.run("text.insert", &json!({"text": " Bold."})).unwrap();
    writer.run("file.save", &json!({})).expect("a formatting change in a document made here saves too");
    let mut again = Session::new(wordcraft_doc::Document::default());
    again.run("file.open", &json!({"path": new.to_string_lossy()})).unwrap();
    let text = again.run("document.text", &json!({})).map(|v| v.to_string()).unwrap_or_default();
    assert!(text.contains("made-up second line") && text.contains("Bold."), "reopened with what was typed: {text}");
    writer.run("file.save", &json!({"path": dir.join("other.odt").to_string_lossy()})).expect("a new path in another format uses the writer (decision 10, revised)");

    let open = || {
        let mut s = Session::new(wordcraft_doc::Document::default());
        s.run("file.open", &json!({"path": path})).unwrap();
        s
    };
    let mut s = open();
    s.run("file.save", &json!({})).expect("unchanged document");
    assert_eq!(std::fs::read(&file).unwrap(), original, "an unchanged document keeps its bytes");

    s.run("text.newParagraph", &json!({})).unwrap();
    let refused = s.run("file.save", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("inserted or deleted"), "{refused}");

    let mut s = open();
    s.run("select.all", &json!({})).unwrap();
    s.run("format.bold", &json!({})).unwrap();
    let refused = s.run("file.save", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("formatting"), "{refused}");
    assert_eq!(std::fs::read(&file).unwrap(), original);
    assert!(asked.try_recv().is_err(), "AIVE is asked only for text edits");

    // changed outside while open: refused, and the outside change stays
    let mut s = open();
    s.run("text.insert", &json!({"text": "Now "})).unwrap();
    let outside = [original.as_slice(), b"outside"].concat();
    std::fs::write(&file, &outside).unwrap();
    let refused = s.run("file.save", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("changed outside AIVE Editor"), "{refused}");
    assert_eq!(std::fs::read(&file).unwrap(), outside);
    std::fs::write(&file, &original).unwrap();

    // an answer that does not read back as the screen is never written over the original
    let mut s = open();
    s.run("text.insert", &json!({"text": "Now "})).unwrap();
    assert!(s.run("file.save", &json!({})).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), original);
    assert!(!file.with_extension("docx.aive-saving").exists());

    // a write stopped before the rename (here by the check failing) leaves the original; a left-over temporary file does no harm
    assert!(wordcraft_engine::aive_save::replace(&file, b"half", Some(&original), |_| Err("stopped".into())).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), original);
    std::fs::write(file.with_extension("docx.aive-saving"), b"half").unwrap();
    let _ = open();
    assert!(!file.with_extension("docx.aive-saving").exists(), "a left-over temporary file goes at the next open");

    // at most ten backups per document, the oldest first to go
    let many = dir.join("many.docx");
    for version in 0..14u8 {
        wordcraft_engine::aive_save::replace(&many, &[version], None, |_| Ok(())).unwrap();
    }
    let mut kept: Vec<_> = std::fs::read_dir(backup_dir())
        .unwrap()
        .flatten()
        .filter(|f| f.file_name().to_string_lossy().starts_with("many-"))
        .map(|f| f.path())
        .collect();
    kept.sort();
    let versions: Vec<u8> = kept.iter().map(|f| std::fs::read(f).unwrap()[0]).collect();
    assert_eq!(versions, (3..13).collect::<Vec<u8>>(), "the ten newest previous versions");

    // the real thing: a text edit, backed up first
    let good = dir.join("good.docx");
    let mut edited = open();
    edited.run("text.insert", &json!({"text": "Now "})).unwrap();
    edited.run("file.save", &json!({"path": good.to_string_lossy(), "copy": true})).unwrap();
    *answer.lock().unwrap() = std::fs::read(&good).unwrap();
    while asked.try_recv().is_ok() {}
    let mut s = open();
    s.run("text.insert", &json!({"text": "Now "})).unwrap();
    s.run("file.save", &json!({})).expect("a text edit");
    let body: serde_json::Value = serde_json::from_str(&asked.recv().unwrap()).unwrap();
    assert_eq!(body["opened"][0], "A made-up first line.");
    assert_eq!(body["paragraphs"][0], "Now A made-up first line.");
    assert_eq!(std::fs::read(&file).unwrap(), std::fs::read(&good).unwrap());
    let kept: Vec<_> = std::fs::read_dir(backup_dir()).unwrap().flatten().collect();
    assert!(kept.iter().any(|f| std::fs::read(f.path()).unwrap() == original), "the previous version is kept");
    let _ = std::fs::remove_dir_all(dir);
}

/// Decision 12: a password-protected .docx opened from disk is never overwritten by the writer; Save As writes a new file.
#[test]
fn a_password_protected_docx_is_not_overwritten_but_save_as_works() {
    let dir = std::env::temp_dir().join(format!("aive-pw-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("secret.docx");
    let mut maker = Session::new(wordcraft_doc::Document::default());
    maker.run("text.insert", &json!({"text": "Locked text."})).unwrap();
    maker.run("file.save", &json!({"path": file.to_string_lossy(), "password": "pw"})).unwrap();
    let original = std::fs::read(&file).unwrap();

    let mut s = Session::new(wordcraft_doc::Document::default());
    s.run("file.open", &json!({"path": file.to_string_lossy(), "password": "pw"})).unwrap();
    s.run("text.insert", &json!({"text": "More "})).unwrap();
    let refused = s.run("file.save", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("password-protected") && refused.contains("Save As"), "{refused}");
    assert_eq!(std::fs::read(&file).unwrap(), original, "the original is untouched");

    let copy = dir.join("copy.docx");
    s.run("file.saveAs", &json!({"path": copy.to_string_lossy(), "password": "pw"})).expect("Save As uses the writer");
    assert!(copy.exists());
}
