#!/usr/bin/env python3
"""Generate a raw RGB wallpaper (640x400) for Syro OS from assets/wallpapers."""
import glob
import os
import sys

W, H = 640, 400


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    out = os.path.join(root, "target", "syro", "wallpaper.rgb")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    files = sorted(glob.glob(os.path.join(root, "assets", "wallpapers", "*.jpg")))
    data = None
    if files:
        try:
            from PIL import Image, ImageOps

            img = Image.open(files[0]).convert("RGB")
            img = ImageOps.fit(img, (W, H), Image.LANCZOS)
            data = img.tobytes()
        except Exception as e:  # pragma: no cover
            print("wallpaper: PIL failed:", e, file=sys.stderr)
    if data is None:
        buf = bytearray()
        for y in range(H):
            for x in range(W):
                buf += bytes(
                    (
                        int(20 + 60 * x / W),
                        int(30 + 60 * y / H),
                        int(90 + 80 * (x + y) / (W + H)),
                    )
                )
        data = bytes(buf)
    with open(out, "wb") as f:
        f.write(data)
    print("wallpaper: wrote", out, len(data), "bytes")


if __name__ == "__main__":
    main()
