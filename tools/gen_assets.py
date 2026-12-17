#!/usr/bin/env python3
"""Convert Syro OS repository assets into compact runtime textures.

The compositor has no JPEG/PNG decoder, so images are converted at build time
to SYRTEX01: magic(8) | w:u16 | h:u16 | palette[256*3] | indices[w*h].
Every asset in assets/ is registered in generated/assets.idx so the OS can
enumerate and use all of them.
"""
import os, struct, sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "assets"
OUT = SRC / "generated"
MAGIC = b"SYRTEX01"


def texture(src: Path, dst: Path, size):
    im = Image.open(src).convert("RGB")
    im = im.resize(size, Image.LANCZOS).quantize(colors=256, method=Image.Quantize.MEDIANCUT)
    pal = im.getpalette()
    pal = (pal + [0, 0, 0] * 256)[: 256 * 3]
    px = im.tobytes()
    dst.parent.mkdir(parents=True, exist_ok=True)
    with dst.open("wb") as f:
        f.write(MAGIC)
        f.write(struct.pack("<HH", size[0], size[1]))
        f.write(bytes(pal))
        f.write(px)
    return len(px) + 768 + 12


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    idx = []
    total = 0

    # Wallpapers: 16:10 to match the 1280x800 framebuffer, scaled up at runtime.
    wdir = SRC / "wallpapers"
    wfiles = sorted(wdir.glob("*.jpg"))
    for n, p in enumerate(wfiles):
        dst = OUT / "wallpapers" / (p.stem.replace(" ", "_") + ".tex")
        total += texture(p, dst, (320, 200))
        idx.append(("wallpaper", p.stem, str(p.relative_to(ROOT)),
                    str(dst.relative_to(ROOT)), f"wal:{n}"))
    print(f"wallpapers: {len(wfiles)}")

    # Icons: 32x32 for taskbar / start menu / file manager.
    idir = SRC / "icons"
    ifiles = sorted([p for p in idir.iterdir() if p.suffix.lower() in (".png", ".jpg")])
    for p in ifiles:
        dst = OUT / "icons" / (p.stem.replace(" ", "_") + ".tex")
        total += texture(p, dst, (32, 32))
        idx.append(("icon", p.stem, str(p.relative_to(ROOT)),
                    str(dst.relative_to(ROOT)), "icon-ui"))
    print(f"icons: {len(ifiles)}")

    # Theme previews: small thumbnails for the Settings picker.
    tdir = SRC / "themes"
    tfiles = sorted(tdir.glob("*.jpg"))
    for p in tfiles:
        dst = OUT / "themes" / (p.stem.replace(" ", "_") + ".tex")
        total += texture(p, dst, (96, 54))
        idx.append(("theme-preview", p.stem, str(p.relative_to(ROOT)),
                    str(dst.relative_to(ROOT)), "theme-preview"))
    print(f"theme previews: {len(tfiles)}")

    # Text assets are registered with their exact role.
    for p in sorted(tdir.glob("*.toml")):
        idx.append(("theme", p.stem, str(p.relative_to(ROOT)), "", "theme-def"))
    for p in sorted((SRC / "translations").rglob("*.po")):
        locale = p.parent.name
        idx.append(("translation", locale, str(p.relative_to(ROOT)), "", f"i18n:{locale}"))
    # MP3s are registered for the audio service (null sink plays by id).
    for p in sorted((SRC / "sounds").glob("*.mp3")):
        role = "sound"
        low = p.stem.lower()
        if "startup" in low: role = "login-sound"
        elif "ui-pop" in low: role = "notification-sound"
        elif "info" in low: role = "system-info-sound"
        elif "bird" in low or "river" in low or "water" in low or "fire" in low: role = "ambient-sound"
        elif "funny" in low: role = "error-sound"
        idx.append((role, p.stem, str(p.relative_to(ROOT)), "", f"audio:{p.stem}"))

    with (OUT / "assets.idx").open("w") as f:
        f.write("# kind|id|source|runtime|role\n")
        for row in idx:
            f.write("|".join(row) + "\n")

    print(f"assets registered: {len(idx)}")
    print(f"runtime texture bytes: {total} ({total/1024:.0f} KiB)")


if __name__ == "__main__":
    main()
