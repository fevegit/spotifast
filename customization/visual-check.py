"""Capture or check deterministic demo pages on a separate Windows desktop."""
import argparse
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
PAGES = {"home": "home", "liked": "liked", "playlist": "playlist:pl1",
         "search": "search", "album": "album:alb0", "artist": "artist:art0"}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("executable", type=Path)
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    exe = args.executable.resolve(strict=True)
    gold = ROOT / "visual"
    if args.record:
        gold.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        for name, page in PAGES.items():
            shot = gold / f"{name}.png" if args.record else Path(temp) / f"{name}.png"
            subprocess.run([sys.executable, str(ROOT / "isolated-demo.py"), str(exe),
                            "--demo", "--demo-language", "es", "--demo-page", page,
                            "--demo-size", "1280x800", "--demo-shot-delay", "8000",
                            "--demo-shot", str(shot)], check=True, timeout=50,
                           stdout=subprocess.DEVNULL)
            if not shot.is_file():
                raise RuntimeError(f"No capture for {name}")
            if not args.record:
                subprocess.run([sys.executable, str(ROOT / "compare.py"),
                                str(gold / shot.name), str(shot)], check=True, timeout=15)
            print(name, flush=True)

if __name__ == "__main__":
    main()
