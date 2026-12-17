#!/usr/bin/env bash
# AIVE Editor's build sandbox: no network, no home folder. Dependencies come from a cargo home filled earlier by `cargo fetch --locked`.
#   aive-sandbox.sh <command...>     e.g. aive-sandbox.sh cargo build --release --locked --offline -p wordcraft
set -euo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
CARGO="${AIVE_CARGO_HOME:-$HOME/Documents/wordcraft-ref/cargo-home}"
mkdir -p "$SRC/target"
exec bwrap --unshare-all --die-with-parent --new-session --clearenv \
  --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib /lib64 \
  --ro-bind-try /etc/ld.so.cache /etc/ld.so.cache --ro-bind-try /etc/alternatives /etc/alternatives --ro-bind-try /etc/fonts /etc/fonts \
  --proc /proc --dev /dev --tmpfs /tmp --dir /tmp/home --setenv PATH /usr/bin --setenv HOME /tmp/home --setenv AIVE_BACKUPS /tmp/home/test-backups --setenv LANG C.UTF-8 \
  --bind "$SRC" "$SRC" --ro-bind "$CARGO" "$CARGO" --setenv CARGO_HOME "$CARGO" --setenv CARGO_TARGET_DIR "$SRC/target" --chdir "$SRC" "$@"
