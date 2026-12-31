"""Capture an existing Windows window without activating or opening it."""
import argparse
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
from PIL import Image, ImageStat

u = c.WinDLL("user32", use_last_error=True)
g = c.WinDLL("gdi32", use_last_error=True)
u.SetProcessDpiAwarenessContext(c.c_void_p(-4))
u.GetWindowRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
u.GetDC.argtypes = [w.HWND]
u.GetDC.restype = w.HDC
u.ReleaseDC.argtypes = [w.HWND, w.HDC]
u.PrintWindow.argtypes = [w.HWND, w.HDC, w.UINT]
g.CreateCompatibleDC.argtypes = [w.HDC]
g.CreateCompatibleDC.restype = w.HDC
g.CreateCompatibleBitmap.argtypes = [w.HDC, c.c_int, c.c_int]
g.CreateCompatibleBitmap.restype = w.HBITMAP
g.SelectObject.argtypes = [w.HDC, w.HGDIOBJ]
g.SelectObject.restype = w.HGDIOBJ
g.DeleteObject.argtypes = [w.HGDIOBJ]
g.DeleteDC.argtypes = [w.HDC]

class BitmapInfo(c.Structure):
    _fields_ = [("size", w.DWORD), ("width", w.LONG), ("height", w.LONG),
                ("planes", w.WORD), ("bits", w.WORD), ("compression", w.DWORD),
                ("image_size", w.DWORD), ("xppm", w.LONG), ("yppm", w.LONG),
                ("used", w.DWORD), ("important", w.DWORD), ("colors", w.DWORD * 3)]

g.GetDIBits.argtypes = [w.HDC, w.HBITMAP, w.UINT, w.UINT, c.c_void_p,
                         c.POINTER(BitmapInfo), w.UINT]
p = argparse.ArgumentParser()
p.add_argument("hwnd", type=int)
p.add_argument("output", type=Path)
args = p.parse_args()
hwnd = w.HWND(args.hwnd)
rect = w.RECT()
if not u.GetWindowRect(hwnd, c.byref(rect)):
    raise SystemExit("GetWindowRect failed")
width, height = rect.right - rect.left, rect.bottom - rect.top
if not (0 < width <= 8192 and 0 < height <= 8192):
    raise SystemExit("Invalid window dimensions")
screen = u.GetDC(None)
dc = g.CreateCompatibleDC(screen)
bitmap = g.CreateCompatibleBitmap(screen, width, height)
old = g.SelectObject(dc, bitmap)
try:
    if not u.PrintWindow(hwnd, dc, 2):
        raise SystemExit("PrintWindow failed")
    g.SelectObject(dc, old)
    info = BitmapInfo()
    info.size, info.width, info.height = 40, width, -height
    info.planes, info.bits = 1, 32
    pixels = c.create_string_buffer(width * height * 4)
    if g.GetDIBits(dc, bitmap, 0, height, pixels, c.byref(info), 0) != height:
        raise SystemExit("GetDIBits failed")
    image = Image.frombuffer("RGB", (width, height), pixels, "raw", "BGRX", 0, 1)
    if max(ImageStat.Stat(image).stddev) < 3:
        raise SystemExit("Blank capture; GPU window may not support PrintWindow")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    image.save(args.output)
finally:
    g.DeleteObject(bitmap)
    g.DeleteDC(dc)
    u.ReleaseDC(None, screen)
