import sys
from PIL import Image, ImageChops, ImageStat

with Image.open(sys.argv[1]) as expected, Image.open(sys.argv[2]) as actual:
    if expected.size != actual.size:
        raise SystemExit(f"Screenshot size changed: {expected.size} -> {actual.size}")
    a = expected.convert("RGB").resize((96, 64))
    b = actual.convert("RGB").resize((96, 64))
    rms = max(ImageStat.Stat(ImageChops.difference(a, b)).rms)
    print(f"Visual RMS: {rms:.2f}")
    if rms > 18:
        raise SystemExit("Visual regression exceeds threshold")
