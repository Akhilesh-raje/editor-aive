//! The control channel's token file, one rule for the app (which writes it) and the MCP bridge
//! (which reads it): `<settings>/control-key.<instance>`. See `docs/control-protocol.md`, Token.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::path::{Path, PathBuf};

/// The folder the desktop app chose before any of its state was read: a Launcher-selected
/// Nightly profile (`launch_profile`). Set once, at startup, before the first [`settings_dir`]
/// call; tests and the CLI leave it unset.
static CHOSEN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Point [`settings_dir`] at `dir` for this process. Fails when a folder was already chosen.
pub fn use_settings_dir(dir: PathBuf) -> Result<(), String> {
    CHOSEN.set(dir).map_err(|_| "the settings folder was already selected".into())
}

/// The app's settings folder (preferences, logs, token files): macOS
/// `~/Library/Application Support/AIVE Editor`, Windows `%APPDATA%\AIVE Editor`, otherwise
/// `$XDG_CONFIG_HOME/aive-editor` or `~/.config/aive-editor`.
/// A folder chosen by the app through [`use_settings_dir`] wins: it is a launch decision, not
/// an environment variable a child or a wrapper might have inherited. `WORDCRAFT_PROFILE_DIR`
/// overrides the entire folder for isolated runs otherwise.
pub fn settings_dir() -> Option<PathBuf> {
    settings_dir_with(CHOSEN.get(), |k| std::env::var_os(k))
}

fn settings_dir_with(chosen: Option<&PathBuf>, mut env: impl FnMut(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    if let Some(path) = chosen {
        return Some(path.clone());
    }
    if let Some(path) = env("WORDCRAFT_PROFILE_DIR").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    platform_settings_dir_for(env)
}

/// The platform's own folder, when nothing chose one (see [`settings_dir`]).
#[cfg(test)]
fn platform_settings_dir() -> Option<PathBuf> {
    platform_settings_dir_for(|k| std::env::var_os(k))
}

fn platform_settings_dir_for(env: impl FnMut(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    platform_dir_named(env, ["AIVE Editor", "aive-editor"])
}

/// AIVE: the platform folder under `names` ([macOS and Windows, other]).
fn platform_dir_named(mut env: impl FnMut(&str) -> Option<std::ffi::OsString>, names: [&str; 2]) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        env("HOME").map(|h| PathBuf::from(h).join("Library/Application Support").join(names[0]))
    } else if cfg!(windows) {
        env("APPDATA").map(|a| PathBuf::from(a).join(names[0]))
    } else {
        env("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".config"))).map(|c| c.join(names[1]))
    }
}

/// AIVE: copies the settings folder WordCraft used into AIVE Editor's, once, when AIVE Editor has none yet. The old
/// folder is never changed or deleted. Returns the folder copied from.
pub fn migrate_old_settings() -> std::io::Result<Option<PathBuf>> {
    let env = |k: &str| std::env::var_os(k);
    let (Some(new), Some(old)) = (platform_settings_dir_for(env), platform_dir_named(env, ["WordCraft", "wordcraft"])) else { return Ok(None) };
    migrate_between(&old, &new)
}

fn migrate_between(old: &Path, new: &Path) -> std::io::Result<Option<PathBuf>> {
    if new.exists() || !old.is_dir() {
        return Ok(None);
    }
    // Copied beside the new folder first, then renamed into place: a stopped copy leaves no half folder behind.
    let partial = new.with_extension("migrating");
    let _ = std::fs::remove_dir_all(&partial);
    copy_tree(old, &partial)?;
    std::fs::rename(&partial, new)?;
    Ok(Some(old.to_path_buf()))
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// The `instance-id=` value of a `/.flatpak-info` file, only when it is `[A-Za-z0-9_-]+` (it
/// becomes part of a file name).
pub fn parse_instance_id(info: &str) -> Option<String> {
    let v = info.lines().find_map(|l| l.strip_prefix("instance-id="))?.trim();
    (!v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then(|| v.to_string())
}

/// The Flatpak instance id, or `None` outside Flatpak.
pub fn instance_id() -> Option<String> {
    parse_instance_id(&std::fs::read_to_string("/.flatpak-info").ok()?)
}

/// The token file `<settings>/control-key.<instance>`, with `<instance>` the Flatpak instance id
/// or `local-<port>`.
pub fn key_path(settings: &Path, port: u16) -> PathBuf {
    key_path_for(settings, instance_id().as_deref(), port)
}

fn key_path_for(settings: &Path, instance: Option<&str>, port: u16) -> PathBuf {
    match instance {
        Some(id) => settings.join(format!("control-key.{id}")),
        None => settings.join(format!("control-key.local-{port}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_are_copied_once_and_kept() {
        let base = std::env::temp_dir().join(format!("aive-migrate-{}", std::process::id()));
        let (old, new) = (base.join("wordcraft"), base.join("aive-editor"));
        std::fs::create_dir_all(old.join("Templates")).unwrap();
        std::fs::write(old.join("settings.json"), "{}").unwrap();
        std::fs::write(old.join("Templates/a.dotx"), "t").unwrap();
        assert_eq!(migrate_between(&old, &new).unwrap(), Some(old.clone()));
        assert_eq!(std::fs::read_to_string(new.join("Templates/a.dotx")).unwrap(), "t");
        assert!(old.join("settings.json").exists());
        std::fs::write(new.join("settings.json"), "changed").unwrap();
        assert_eq!(migrate_between(&old, &new).unwrap(), None);
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "changed");
        let _ = std::fs::remove_dir_all(base);
    }
    use std::path::Path;

    #[test]
    fn instance_id_only_safe_values() {
        assert_eq!(parse_instance_id("[Instance]\ninstance-id=abc_123-X\n").as_deref(), Some("abc_123-X"));
        assert_eq!(parse_instance_id("instance-id= 42 \n").as_deref(), Some("42"));
        // It ends up in a file name.
        assert_eq!(parse_instance_id("instance-id=../etc\n"), None);
        assert_eq!(parse_instance_id("instance-id=a/b\n"), None);
        assert_eq!(parse_instance_id("instance-id=a b\n"), None);
        assert_eq!(parse_instance_id("instance-id=..\n"), None);
        assert_eq!(parse_instance_id("instance-id=\n"), None);
        assert_eq!(parse_instance_id("app=app.aive.editor\n"), None);
    }

    #[test]
    fn a_chosen_folder_wins_over_the_environment() {
        // The chosen folder is process-wide and set once, so this test only reads the rule when
        // nothing chose one (the crate's own tests and the CLI never do).
        if CHOSEN.get().is_none() {
            assert_eq!(settings_dir(), super::platform_settings_dir());
            assert!(use_settings_dir(PathBuf::from("/chosen/profile")).is_ok());
            assert_eq!(settings_dir().as_deref(), Some(std::path::Path::new("/chosen/profile")));
            assert!(use_settings_dir(PathBuf::from("/other")).is_err(), "the folder is selected once");
        }
    }

    #[test]
    fn key_file_per_instance() {
        let dir = Path::new("/settings/wordcraft");
        assert_eq!(key_path_for(dir, Some("1234"), 7981), dir.join("control-key.1234"));
        assert_eq!(key_path_for(dir, None, 7981), dir.join("control-key.local-7981"));
        assert_eq!(key_path_for(dir, None, 7982), dir.join("control-key.local-7982"));
        if instance_id().is_none() {
            assert_eq!(key_path(dir, 7981), dir.join("control-key.local-7981"));
        }
    }

    #[test]
    fn settings_dir_is_the_apps_folder() {
        let default_dir = settings_dir_with(None, |key| match key {
            "HOME" | "APPDATA" | "XDG_CONFIG_HOME" => Some("/tmp/base".into()),
            _ => None,
        })
        .expect("settings_dir should return Some when platform env var is set");
        let default_name = default_dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        assert!(default_name == "aive-editor" || default_name == "AIVE Editor", "{}", default_dir.display());
        assert_eq!(settings_dir_with(None, |_| None), None);

        let override_dir = settings_dir_with(None, |key| (key == "WORDCRAFT_PROFILE_DIR").then(|| "/tmp/profile".into()));
        assert_eq!(override_dir.as_deref(), Some(Path::new("/tmp/profile")));

        let empty_override = settings_dir_with(None, |key| match key {
            "WORDCRAFT_PROFILE_DIR" => Some("".into()),
            "HOME" | "APPDATA" | "XDG_CONFIG_HOME" => Some("/tmp/base".into()),
            _ => None,
        });
        assert_eq!(empty_override, Some(default_dir));
    }
}
