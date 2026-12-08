"""AIVE patch 005: every icon and logo file shows the AIVE icon (aive/icon.svg). Files are overwritten, never removed."""
import struct, subprocess
files = subprocess.run(["git", "ls-files", "assets/app-icon", "docs/brand"], capture_output=True, text=True, check=True).stdout.split()
def png(size):
    return subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "aive/icon.svg"], capture_output=True, check=True).stdout
for f in files:
    if f.endswith(".png"):
        size = int(subprocess.run(["magick", "identify", "-format", "%w", f], capture_output=True, text=True, check=True).stdout)
        open(f, "wb").write(png(size))
    elif f.endswith(".svg"):
        open(f, "wb").write(open("aive/icon.svg", "rb").read())
    elif f.endswith(".ico"):
        subprocess.run(["magick", "png:-", "-define", "icon:auto-resize=256,48,32,16", f], input=png(256), check=True)
    elif f.endswith(".icns"):
        body = b"".join(kind + struct.pack(">I", len(data) + 8) + data for kind, data in ((k, png(s)) for k, s in ((b"icp4", 16), (b"icp5", 32), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024))))
        open(f, "wb").write(b"icns" + struct.pack(">I", len(body) + 8) + body)
