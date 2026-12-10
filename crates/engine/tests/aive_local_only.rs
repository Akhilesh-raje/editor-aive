//! AIVE gate (d): the one HTTP library in this program refuses every address but this machine's.
fn refused(url: &str) -> bool {
    ureq::get(url).call().err().is_some_and(|e| e.to_string().contains("local only"))
}

#[test]
fn only_this_machine_may_be_called() {
    for url in [
        "https://github.com/storytold/craft-i18n/releases/download/language-packs-2/index.json",
        "http://93.184.216.34/",
        "http://10.0.0.1/",
        "http://localhost.example.com/",
    ] {
        assert!(refused(url), "{url}");
    }
    for url in ["http://127.0.0.1:9/", "http://localhost:9/", "http://[::1]:9/"] {
        assert!(!refused(url), "{url}");
    }
}
