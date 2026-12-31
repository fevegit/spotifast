import re
import subprocess
import sys
from pathlib import Path

previous, *files = sys.argv[1:]
for filename in files:
    if filename not in ("Cargo.toml", "Cargo.lock"):
        raise SystemExit(f"Unexpected conflict: {filename}")
    pattern = (r'(?m)^name = "spotifast"\nversion = "[^"]+"' if filename.endswith("lock")
               else r'(?m)^version = "[^"]+"')
    def normalized(ref):
        data = subprocess.check_output(["git", "show", f"{ref}:{filename}"], text=True, encoding="utf-8")
        result, count = re.subn(pattern, "PACKAGE_VERSION", data, count=1)
        if count != 1:
            raise SystemExit(f"Cannot identify package version in {filename}")
        return result
    if normalized("HEAD") != normalized(previous):
        raise SystemExit(f"Local changes in {filename} require manual resolution")
