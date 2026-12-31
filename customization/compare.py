import sys
from PIL import Image, ImageChops, ImageStat

def score(a, b):
    return max(ImageStat.Stat(ImageChops.difference(a, b)).rms)

with Image.open(sys.argv[1]) as expected, Image.open(sys.argv[2]) as actual:
    if expected.size != actual.size:
        raise SystemExit(f"Screenshot size changed: {expected.size} -> {actual.size}")
    a = expected.convert("RGB").resize((384, 240))
    b = actual.convert("RGB").resize((384, 240))
    if max(ImageStat.Stat(b).stddev) < 8:
        raise SystemExit("Capture is blank")
    rms = score(a, b)
    local = max(score(a.crop((x, y, x + 48, y + 40)), b.crop((x, y, x + 48, y + 40)))
                for x in range(0, 384, 48) for y in range(0, 240, 40))
    print(f"Visual RMS {rms:.2f}, worst region {local:.2f}")
    if rms > 18 or local > 35:
        raise SystemExit("Visual regression exceeds threshold")
