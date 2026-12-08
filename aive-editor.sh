#!/usr/bin/env bash
# Opens AIVE Editor in a sandbox: your home folder is hidden; it can read and write only ~/.aive/wordcraft-docs.
# It is given your Wayland display socket (a window cannot open without it).
#   aive-editor.sh                 no network at all (the AIVE panel shows "AIVE offline")
#   aive-editor.sh --with-aive     shares the host network so the panel can reach 127.0.0.1:8000; the editor itself refuses every non-local address
set -euo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
DOCS="$HOME/.aive/wordcraft-docs"
SOCK="${XDG_RUNTIME_DIR:?}/${WAYLAND_DISPLAY:?needs a Wayland session}"
net=()
if [ "${1:-}" = "--with-aive" ]; then net=(--share-net); shift; fi
BACKUPS="$HOME/.aive/editor-backups"
mkdir -p "$DOCS" "$BACKUPS"
exec bwrap --unshare-all "${net[@]}" --die-with-parent --new-session --clearenv \
  --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib /lib64 \
  --ro-bind-try /etc/ld.so.cache /etc/ld.so.cache --ro-bind-try /etc/alternatives /etc/alternatives --ro-bind-try /etc/fonts /etc/fonts \
  --proc /proc --dev /dev --dev-bind-try /dev/dri /dev/dri --ro-bind /sys /sys --tmpfs /tmp --dir /tmp/home --dir /tmp/run \
  --ro-bind "$SOCK" /tmp/run/wayland-0 --setenv XDG_RUNTIME_DIR /tmp/run --setenv WAYLAND_DISPLAY wayland-0 \
  --setenv PATH /usr/bin --setenv HOME /tmp/home --setenv LANG C.UTF-8 \
  --bind "$DOCS" "$DOCS" --bind "$BACKUPS" /tmp/backups --setenv AIVE_BACKUPS /tmp/backups --ro-bind "$SRC/target/release/wordcraft" /opt/aive-editor --chdir "$DOCS" /opt/aive-editor "$@"
