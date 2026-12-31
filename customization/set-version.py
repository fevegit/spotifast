import re
import sys
from pathlib import Path

version = sys.argv[1]
if not re.fullmatch(r"v\d+\.\d+\.\d+", version):
    raise SystemExit("Expected a stable upstream tag")
major, minor, patch = map(int, version[1:].split("."))
custom = f"{major}.{minor}.{patch + 100}"
for filename in ("Cargo.toml", "Cargo.lock"):
    path = Path(filename)
    text = path.read_text(encoding="utf-8")
    if filename.endswith("lock"):
        pattern = r'(?m)^name = "spotifast"\nversion = "[^"]+"'
        replacement = f'name = "spotifast"\nversion = "{custom}"'
    else:
        pattern = r'(?m)^version = "[^"]+"'
        replacement = f'version = "{custom}"'
    text, count = re.subn(pattern, replacement, text, count=1)
    if count != 1:
        raise SystemExit(f"Cannot set version in {filename}")
    path.write_text(text, encoding="utf-8")
Path("customization/upstream-version").write_text(version + "\n", encoding="ascii")
