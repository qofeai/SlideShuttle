"""Ingest, normalize, and inspect local or agent-found images for a SlideShuttle deck.

SlideShuttle requires PNG or JPEG images stored inside the deck project directory.
The Agent searches for images using its own web search, browser, or local file tools,
then uses this helper to place, validate, convert, and inspect them:
  - `add`:     Copy (and convert WebP/HEIC/BMP/TIFF if needed) local image files or folders
               into `<deck>/media/`, verify PNG/JPEG bytes & dimensions, and emit XML.
  - `fetch`:   Download an image URL that the Agent found into `<deck>/media/`, validate/convert
               it to PNG/JPEG, record attribution in `CREDITS.md`, and emit XML.
  - `inspect`: Audit all images in `<deck>/media/` (format, dimensions, orientation, size).
"""
import argparse
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

USER_AGENT = "SlideShuttle-Media/0.3 (+https://github.com/qofeai/SlideShuttle)"
SUPPORTED_EXT = {".png", ".jpg", ".jpeg"}
CONVERTIBLE_EXT = {".webp", ".bmp", ".tif", ".tiff", ".heic", ".avif", ".gif"}
MAX_RECOMMENDED_BYTES = 8 * 1024 * 1024


def slugify(name: str) -> str:
    cleaned = re.sub(r"[^A-Za-z0-9._-]+", "-", name.strip().lower()).strip("-._")
    return cleaned[:64] or "image"


def sniff_image(data: bytes) -> tuple[str | None, int | None, int | None]:
    """Pure-Python magic-byte and pixel-dimension parser for PNG and JPEG."""
    if len(data) >= 24 and data[:8] == b"\x89PNG\r\n\x1a\n":
        w, h = struct.unpack(">II", data[16:24])
        return "png", w, h
    if len(data) >= 4 and data[:2] == b"\xff\xd8":
        i = 2
        n = len(data)
        while i + 9 < n:
            if data[i] != 0xFF:
                i += 1
                continue
            while i < n and data[i] == 0xFF:
                i += 1
            if i >= n:
                break
            marker = data[i]
            i += 1
            if marker in (0xD8, 0xD9, 0x01) or (0xD0 <= marker <= 0xD7):
                continue
            if i + 2 > n:
                break
            length = struct.unpack(">H", data[i : i + 2])[0]
            if length < 2 or i + length > n:
                break
            if marker in (0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF):
                if i + 7 <= n:
                    h, w = struct.unpack(">HH", data[i + 3 : i + 7])
                    return "jpg", w, h
                break
            i += length
        return "jpg", None, None
    return None, None, None


def orientation_of(w: int | None, h: int | None) -> str:
    if not w or not h:
        return "unknown"
    ratio = w / h
    if ratio >= 1.15:
        return "landscape"
    if ratio <= 0.87:
        return "portrait"
    return "square"


def convert_to_png_or_jpg(src: Path, dest: Path) -> bool:
    """Convert WebP/HEIC/TIFF/BMP to PNG or JPEG using available local tools."""
    try:
        from PIL import Image  # type: ignore

        with Image.open(src) as im:
            if dest.suffix.lower() in (".jpg", ".jpeg"):
                im.convert("RGB").save(dest, "JPEG", quality=90)
            else:
                im.convert("RGBA").save(dest, "PNG")
        return dest.is_file()
    except Exception:
        pass
    for tool in ("magick", "convert"):
        exe = shutil.which(tool)
        if exe:
            r = subprocess.run([exe, str(src), str(dest)], capture_output=True, timeout=60)
            if r.returncode == 0 and dest.is_file():
                return True
    ffmpeg = shutil.which("ffmpeg")
    if ffmpeg:
        r = subprocess.run(
            [ffmpeg, "-y", "-i", str(src), "-frames:v", "1", str(dest)],
            capture_output=True,
            timeout=60,
        )
        if r.returncode == 0 and dest.is_file():
            return True
    sips = shutil.which("sips")
    if sips:
        fmt = "jpeg" if dest.suffix.lower() in (".jpg", ".jpeg") else "png"
        r = subprocess.run(
            [sips, "-s", "format", fmt, str(src), "--out", str(dest)],
            capture_output=True,
            timeout=60,
        )
        if r.returncode == 0 and dest.is_file():
            return True
    return False


def record_credit(out_dir: Path, filename: str, attribution: str, source_url: str | None = None) -> None:
    if not attribution:
        return
    credits_file = out_dir / "CREDITS.md"
    if not credits_file.exists():
        credits_file.write_text("# Media Credits\n\n", encoding="utf-8")
    line = f"- `{filename}`: {attribution}"
    if source_url:
        line += f" ({source_url})"
    existing = credits_file.read_text(encoding="utf-8")
    if line not in existing:
        credits_file.write_text(existing + line + "\n", encoding="utf-8")


def rel_for_deck(dest: Path) -> str:
    if dest.parent.name in ("media", "images", "assets"):
        return f"{dest.parent.name}/{dest.name}"
    return dest.name


def xml_snippet(asset_id: str, rel_src: str, w: int | None, h: int | None) -> dict:
    ori = orientation_of(w, h)
    fit = "cover" if ori in ("landscape", "square") else "contain"
    return {
        "asset": f'<Asset id="{asset_id}" src="{rel_src}"/>',
        "image": f'<Image id="{asset_id}" src="{rel_src}" style="width:100%;height:100%;object-fit:{fit};border-radius:12px"/>',
        "recommendedFit": fit,
    }


def ingest_bytes(data: bytes, out_dir: Path, name: str, original_ext: str = "") -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    fmt, w, h = sniff_image(data)
    slug = slugify(name)
    if fmt is None:
        tmp_in = out_dir / f".tmp-{slug}{original_ext or '.bin'}"
        dest = out_dir / f"{slug}.png"
        try:
            tmp_in.write_bytes(data)
            if not convert_to_png_or_jpg(tmp_in, dest):
                raise ValueError(
                    f"Unsupported image format for {name!r}; SlideShuttle requires PNG or JPEG (and no Pillow/ImageMagick/ffmpeg/sips converter was found)."
                )
            data = dest.read_bytes()
            fmt, w, h = sniff_image(data)
        finally:
            tmp_in.unlink(missing_ok=True)
    else:
        ext = ".png" if fmt == "png" else ".jpg"
        dest = out_dir / f"{slug}{ext}"
        dest.write_bytes(data)

    size_bytes = dest.stat().st_size
    warnings = []
    if size_bytes > MAX_RECOMMENDED_BYTES:
        warnings.append(f"Large file ({size_bytes / 1024 / 1024:.1f} MiB); consider resizing to <= 2000px wide for compact .qppt/.pptx exports.")
    if w and h and max(w, h) < 400:
        warnings.append(f"Low resolution ({w}x{h}); avoid stretching full-bleed on a 1280x720 slide.")
    rel = rel_for_deck(dest)
    return {
        "path": str(dest.resolve()),
        "relativeSrc": rel,
        "format": fmt,
        "width": w,
        "height": h,
        "aspectRatio": round(w / h, 3) if (w and h) else None,
        "orientation": orientation_of(w, h),
        "bytes": size_bytes,
        "warnings": warnings,
        "xml": xml_snippet(slug, rel, w, h),
    }


def cmd_fetch(args) -> dict:
    req = urllib.request.Request(args.url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    parsed = urllib.parse.urlparse(args.url)
    ext = Path(parsed.path).suffix.lower()
    name = args.name or Path(parsed.path).stem or "web-image"
    out_dir = args.out.expanduser().resolve()
    info = ingest_bytes(data, out_dir, name, original_ext=ext)
    if args.attribution:
        record_credit(out_dir, Path(info["path"]).name, args.attribution, args.url)
        info["attribution"] = args.attribution
    return info


def cmd_add(args) -> dict:
    src = args.source.expanduser().resolve()
    out_dir = args.out.expanduser().resolve()
    if not src.exists():
        raise ValueError(f"Local asset does not exist: {src}")
    files = (
        sorted(p for p in src.iterdir() if p.is_file() and p.suffix.lower() in (SUPPORTED_EXT | CONVERTIBLE_EXT))
        if src.is_dir()
        else [src]
    )
    if not files:
        raise ValueError(f"No supported image files found in {src}")
    added = []
    for f in files:
        name = args.name if (args.name and len(files) == 1) else f.stem
        info = ingest_bytes(f.read_bytes(), out_dir, name, original_ext=f.suffix.lower())
        info["sourcePath"] = str(f)
        added.append(info)
    return {"count": len(added), "assets": added}


def cmd_inspect(args) -> dict:
    target = args.dir.expanduser().resolve()
    if not target.is_dir():
        raise ValueError(f"Directory does not exist: {target}")
    items = []
    for p in sorted(target.iterdir()):
        if not p.is_file() or p.name.startswith(".") or p.suffix.lower() == ".md":
            continue
        data = p.read_bytes()
        fmt, w, h = sniff_image(data)
        rel = rel_for_deck(p)
        items.append({
            "file": p.name,
            "relativeSrc": rel,
            "valid": fmt is not None,
            "format": fmt,
            "width": w,
            "height": h,
            "orientation": orientation_of(w, h),
            "bytes": len(data),
        })
    return {"directory": str(target), "count": len(items), "assets": items}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)

    p_add = sub.add_parser("add", help="Ingest a local image file or folder into a deck's media directory")
    p_add.add_argument("source", type=Path, help="Local image file or directory")
    p_add.add_argument("--out", type=Path, required=True, help="Target deck media directory, e.g. deck/media")
    p_add.add_argument("--name", help="Optional target file stem (for single-file add)")

    p_fetch = sub.add_parser("fetch", help="Save an image URL found by the Agent into a deck's media directory")
    p_fetch.add_argument("url", help="Direct image URL found via web search or browser")
    p_fetch.add_argument("--out", type=Path, required=True, help="Target deck media directory, e.g. deck/media")
    p_fetch.add_argument("--name", help="Clean output file stem, e.g. hero-coffee")
    p_fetch.add_argument("--attribution", help="Credit string recorded in media/CREDITS.md")

    p_ins = sub.add_parser("inspect", help="Inspect all images in a deck's media directory")
    p_ins.add_argument("dir", type=Path, help="Deck media directory")

    args = parser.parse_args()
    try:
        fn = {"add": cmd_add, "fetch": cmd_fetch, "inspect": cmd_inspect}[args.command]
        print(json.dumps(fn(args), ensure_ascii=False, indent=2))
        return 0
    except (ValueError, OSError, urllib.error.URLError) as exc:
        print(json.dumps({"status": "error", "error": str(exc)}, ensure_ascii=False, indent=2), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
