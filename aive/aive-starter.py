"""Runs OUTSIDE the editor's sandbox (started by aive-editor.sh --with-aive). Listens on a Unix socket that is bound into
the sandbox; the line "start" starts AIVE's API with its own run.sh unless it already answers. It does nothing else.
    python3 aive/aive-starter.py SOCKET"""
import os, socket, subprocess, sys, urllib.request
from pathlib import Path

AIVE = Path(os.environ.get("AIVE_HOME", Path.home() / "Documents/AIVE"))
LOG = Path.home() / ".aive/api-started-by-editor.log"


def running():
    try:
        with urllib.request.urlopen("http://127.0.0.1:8000/health", timeout=1) as r:
            return r.status == 200
    except OSError:
        return False


def start():
    if running():
        return "AIVE is already running."
    if not (AIVE / "run.sh").exists():
        return f"No run.sh in {AIVE}."
    LOG.parent.mkdir(parents=True, exist_ok=True)
    with open(LOG, "ab") as log:
        child = subprocess.Popen([str(AIVE / "run.sh")], cwd=AIVE, stdout=log, stderr=log, stdin=subprocess.DEVNULL, start_new_session=True)
    if os.environ.get("AIVE_STARTER_PIDFILE"):                # scripted runs stop exactly what they started
        Path(os.environ["AIVE_STARTER_PIDFILE"]).write_text(str(child.pid))
    return "Starting AIVE: this takes up to a minute."


def main(path):
    try:
        os.unlink(path)
    except FileNotFoundError:
        pass
    server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    server.bind(path)
    os.chmod(path, 0o600)
    server.listen(4)
    while True:
        conn, _ = server.accept()
        with conn:
            line = conn.makefile("r").readline().strip()
            conn.sendall(((start() if line == "start" else "Unknown request.") + "\n").encode())


if __name__ == "__main__":
    main(sys.argv[1])
