"""AIVE patch 003: the product's visible name. Replaces the word WordCraft inside text, never in comments or identifiers. Re-runnable after an upstream merge."""
import re, subprocess
files = subprocess.run(["git", "ls-files", "apps/wordcraft", "apps/wordcraft-cli", "crates/ui-egui", "crates/mcp", "crates/engine/src"], capture_output=True, text=True, check=True).stdout.split()
changed = 0
for f in files:
    if not f.endswith((".rs", ".tsv", ".json", ".toml", ".ftl", ".po", ".txt")) or f.endswith(("Cargo.toml", "profile_root.rs", "default_apps.rs")):
        continue
    try:
        old = open(f, encoding="utf-8", newline="").read()
    except UnicodeDecodeError:
        continue
    new = "".join(line if f.endswith(".rs") and line.lstrip().startswith("//") else
                  re.sub(r"\bWordCraft\b", "AIVE Editor", line.replace("ArtCraft Launcher", "the launcher").replace("Join the ArtCraft community on Discord", "Community"))
                  for line in old.splitlines(keepends=True))
    if new != old:
        open(f, "w", encoding="utf-8", newline="").write(new)
        changed += 1
print(changed, "files")
