"""Zero-config runtime bootstrapper for SlideShuttle CLI and curated open-source font packs.

Resolution order for CLI:
  1. Explicit --cli or SLIDESHUTTLE_BIN
  2. Local SlideShuttle repository target/{release,debug}/slide-shuttle
  3. `slide-shuttle` on PATH
  4. Cached prebuilt binary in ~/.cache/slideshuttle/bin/<version>/
  5. Optional auto-download from GitHub Releases (with SHA-256 verification)

Resolution order for fonts:
  - CJK Sans (Noto Sans CJK SC): SLIDESHUTTLE_FONT_DIR -> repo/examples/fonts ->
    ~/.cache/slideshuttle/fonts -> common system font dirs -> pinned GitHub download
  - Latin Editorial Pack (IBM Plex Sans / Serif / Mono, ~1.15 MB total):
    SLIDESHUTTLE_FONT_DIR -> ~/.cache/slideshuttle/fonts -> pinned GitHub download
  - Optional CJK Serif (Noto Serif CJK SC): auto-discovered if installed on system
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import sys
import tarfile
import urllib.error
import urllib.request
import zipfile

DEFAULT_VERSION = "0.3.0"
DEFAULT_RELEASE_BASE = "https://github.com/qofeai/SlideShuttle/releases/download"
CACHE_ROOT = Path(os.environ.get("SLIDESHUTTLE_CACHE_DIR", Path.home() / ".cache" / "slideshuttle")).expanduser()

CJK_SANS_FONTS = [
    {
        "family": "Noto Sans CJK SC",
        "file": "NotoSansCJK-Regular.ttc",
        "sha256": "b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a",
        "url": "https://github.com/notofonts/noto-cjk/raw/Sans2.004/Sans/OTC/NotoSansCJK-Regular.ttc",
    },
    {
        "family": "Noto Sans CJK SC",
        "file": "NotoSansCJK-Bold.ttc",
        "sha256": "faa5f3656a78b2e2d450d27fe8382c778bc2b6bb5ea29c986664a6a435056ceb",
        "url": "https://github.com/notofonts/noto-cjk/raw/Sans2.004/Sans/OTC/NotoSansCJK-Bold.ttc",
    },
]

LATIN_PACK_FONTS = [
    {
        "family": "IBM Plex Sans",
        "file": "IBMPlexSans-Regular.ttf",
        "sha256": "975dcda37d80f038dcd143c22e33ca2d97a0cc5a929aace1c749153b0fe1afa5",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Sans/fonts/complete/ttf/IBMPlexSans-Regular.ttf",
    },
    {
        "family": "IBM Plex Sans",
        "file": "IBMPlexSans-Bold.ttf",
        "sha256": "9e6c74a889a700d707613d24548fe4ffa6bc59559a0689d2cf9e133bdcdafb2f",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Sans/fonts/complete/ttf/IBMPlexSans-Bold.ttf",
    },
    {
        "family": "IBM Plex Serif",
        "file": "IBMPlexSerif-Regular.ttf",
        "sha256": "3764f5ddda8c687a765d0105e2a31cd311fca244239b878cb59fedb069a14dbb",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Serif/fonts/complete/ttf/IBMPlexSerif-Regular.ttf",
    },
    {
        "family": "IBM Plex Serif",
        "file": "IBMPlexSerif-Bold.ttf",
        "sha256": "acb1a816c739eaf36081cb261fe150b1e346276c05c97290fc3cd47e3d011866",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Serif/fonts/complete/ttf/IBMPlexSerif-Bold.ttf",
    },
    {
        "family": "IBM Plex Mono",
        "file": "IBMPlexMono-Regular.ttf",
        "sha256": "fe11304a5fe956d5744e9b6a246cc83d90425245e75a62230044966ca96a7f50",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Mono/fonts/complete/ttf/IBMPlexMono-Regular.ttf",
    },
    {
        "family": "IBM Plex Mono",
        "file": "IBMPlexMono-Bold.ttf",
        "sha256": "ca403c56931baef307d20ba64b69acb71abcad61f75e66414661d57484b690ec",
        "url": "https://raw.githubusercontent.com/IBM/plex/v6.4.0/IBM-Plex-Mono/fonts/complete/ttf/IBMPlexMono-Bold.ttf",
    },
]

OPTIONAL_SYSTEM_CJK_SERIF = [
    ("Noto Serif CJK SC", "NotoSerifCJK-Regular.ttc"),
    ("Noto Serif CJK SC", "NotoSerifCJK-Bold.ttc"),
]

SYSTEM_FONT_DIRS = [
    Path("/usr/share/fonts/opentype/noto"),
    Path("/usr/share/fonts/noto-cjk"),
    Path("/usr/share/fonts/google-noto-cjk"),
    Path("/usr/local/share/fonts"),
    Path.home() / ".local/share/fonts",
    Path.home() / "Library/Fonts",
    Path("/Library/Fonts"),
]


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def download_verified(url: str, dest: Path, expected_sha256: str) -> Path:
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.is_file() and sha256_file(dest) == expected_sha256:
        return dest
    req = urllib.request.Request(url, headers={"User-Agent": "slideshuttle-bootstrap"})
    tmp = dest.with_suffix(dest.suffix + ".part")
    try:
        with urllib.request.urlopen(req, timeout=120) as resp, tmp.open("wb") as out:
            shutil.copyfileobj(resp, out)
        got = sha256_file(tmp)
        if got != expected_sha256:
            tmp.unlink(missing_ok=True)
            raise ValueError(f"SHA-256 mismatch for {dest.name}: expected {expected_sha256}, got {got}")
        tmp.replace(dest)
        return dest
    except Exception:
        tmp.unlink(missing_ok=True)
        raise


def detect_target() -> tuple[str, str, str] | None:
    sys_name = platform.system().lower()
    machine = platform.machine().lower()
    arch = {
        "x86_64": "x86_64",
        "amd64": "x86_64",
        "arm64": "aarch64",
        "aarch64": "aarch64",
    }.get(machine)
    if not arch:
        return None
    if sys_name == "darwin":
        return f"{arch}-apple-darwin", "tar.gz", "slide-shuttle"
    if sys_name == "linux":
        return f"{arch}-unknown-linux-gnu", "tar.gz", "slide-shuttle"
    if sys_name == "windows" and arch == "x86_64":
        return "x86_64-pc-windows-msvc", "zip", "slide-shuttle.exe"
    return None


def find_repository(explicit: str | None = None) -> Path | None:
    selected = explicit or os.environ.get("SLIDESHUTTLE_ROOT")
    if selected:
        path = Path(selected).expanduser().resolve()
        if not (path / "crates/slide-shuttle-cli/Cargo.toml").is_file():
            raise ValueError(f"Not a SlideShuttle repository: {path}")
        return path
    for start in [Path(__file__).resolve().parent, Path.cwd().resolve()]:
        for parent in [start, *start.parents]:
            for candidate in [parent, parent / "SlideShuttle"]:
                if (candidate / "crates/slide-shuttle-cli/Cargo.toml").is_file():
                    return candidate
    return None


def download_release_cli(version: str) -> Path:
    info = detect_target()
    if info is None:
        raise ValueError(f"No prebuilt SlideShuttle binary for {platform.system()} {platform.machine()}")
    target, ext, bin_name = info
    dest_dir = CACHE_ROOT / "bin" / version
    dest_bin = dest_dir / bin_name
    if dest_bin.is_file() and os.access(dest_bin, os.X_OK):
        return dest_bin

    base = os.environ.get("SLIDESHUTTLE_RELEASE_URL", DEFAULT_RELEASE_BASE).rstrip("/")
    archive_name = f"slide-shuttle-{target}.{ext}"
    sums_url = f"{base}/v{version}/SHA256SUMS.txt"
    archive_url = f"{base}/v{version}/{archive_name}"

    req_sums = urllib.request.Request(sums_url, headers={"User-Agent": "slideshuttle-bootstrap"})
    sums_text = urllib.request.urlopen(req_sums, timeout=30).read().decode("utf-8")
    expected = None
    for line in sums_text.splitlines():
        parts = line.strip().split()
        if len(parts) >= 2 and parts[1].lstrip("*") == archive_name:
            expected = parts[0].lower()
            break
    if not expected:
        raise ValueError(f"Archive {archive_name} not listed in {sums_url}")

    req_arc = urllib.request.Request(archive_url, headers={"User-Agent": "slideshuttle-bootstrap"})
    data = urllib.request.urlopen(req_arc, timeout=180).read()
    got = hashlib.sha256(data).hexdigest()
    if got != expected:
        raise ValueError(f"SHA-256 mismatch for {archive_name}: expected {expected}, got {got}")

    dest_dir.mkdir(parents=True, exist_ok=True)
    if ext == "tar.gz":
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
            member = next((m for m in tar.getmembers() if m.isfile() and Path(m.name).name == bin_name), None)
            if member is None:
                raise ValueError(f"{bin_name} missing from {archive_name}")
            extracted = tar.extractfile(member).read()
    else:
        with zipfile.ZipFile(io.BytesIO(data)) as zf:
            name = next((n for n in zf.namelist() if Path(n).name == bin_name), None)
            if name is None:
                raise ValueError(f"{bin_name} missing from {archive_name}")
            extracted = zf.read(name)

    tmp = dest_bin.with_suffix(".part")
    tmp.write_bytes(extracted)
    if os.name != "nt":
        tmp.chmod(tmp.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    tmp.replace(dest_bin)
    return dest_bin


def resolve_cli(
    repo: Path | None,
    explicit_cli: str | None = None,
    allow_download: bool = False,
    which_fn=shutil.which,
) -> Path:
    selected = explicit_cli or os.environ.get("SLIDESHUTTLE_BIN")
    if selected:
        cli = Path(which_fn(selected) or selected).expanduser().resolve()
        if cli.is_file() and os.access(cli, os.X_OK):
            return cli
        raise ValueError(f"Configured SlideShuttle CLI is not executable: {cli}")

    suffix = ".exe" if os.name == "nt" else ""
    if repo:
        candidates = [repo / f"target/{kind}/slide-shuttle{suffix}" for kind in ("release", "debug")]
        existing = [p for p in candidates if p.is_file() and os.access(p, os.X_OK)]
        if existing:
            return max(existing, key=lambda p: p.stat().st_mtime).resolve()

    on_path = which_fn("slide-shuttle")
    if on_path:
        return Path(on_path).resolve()

    version = os.environ.get("SLIDESHUTTLE_VERSION", DEFAULT_VERSION)
    cached = CACHE_ROOT / "bin" / version / f"slide-shuttle{suffix}"
    if cached.is_file() and os.access(cached, os.X_OK):
        return cached.resolve()

    if allow_download:
        try:
            return download_release_cli(version).resolve()
        except (urllib.error.URLError, OSError, ValueError) as exc:
            hint = (
                f"Build locally with `cargo build --release -p slide-shuttle-cli --locked` in {repo}"
                if repo
                else "Install via `cargo install --git https://github.com/qofeai/SlideShuttle slide-shuttle-cli` or pass --cli"
            )
            raise ValueError(f"SlideShuttle CLI auto-download failed ({exc}). {hint}") from exc

    hint = (
        f"Build with `cargo build -p slide-shuttle-cli --locked` in {repo}, pass --cli, or rerun with --bootstrap."
        if repo
        else "Run with --bootstrap to download a prebuilt binary, install `slide-shuttle` on PATH, or pass --cli."
    )
    raise ValueError(f"SlideShuttle CLI not found. {hint}")


def _font_search_dirs(repo: Path | None, cli: Path | None) -> list[Path]:
    dirs: list[Path] = []
    if os.environ.get("SLIDESHUTTLE_FONT_DIR"):
        dirs.append(Path(os.environ["SLIDESHUTTLE_FONT_DIR"]).expanduser())
    if repo:
        dirs.append(repo / "examples/fonts")
    dirs.append(CACHE_ROOT / "fonts")
    if cli:
        dirs.extend([cli.parent / "fonts", cli.parent.parent / "share/fonts", cli.parent.parent / "fonts"])
    dirs.extend(SYSTEM_FONT_DIRS)
    seen, unique = set(), []
    for d in dirs:
        try:
            key = str(d.resolve())
        except OSError:
            key = str(d)
        if key not in seen:
            seen.add(key)
            unique.append(d)
    return unique


def _find_font_file(filename: str, dirs: list[Path]) -> Path | None:
    for d in dirs:
        p = d / filename
        if p.is_file():
            return p.resolve()
    return None


def resolve_fonts(
    repo: Path | None,
    cli: Path | None,
    explicit_fonts: list[Path] | None = None,
    allow_download: bool = False,
) -> tuple[list[Path], list[str], list[str]]:
    """Return (font_paths, available_families, notes)."""
    if explicit_fonts:
        resolved = [p.expanduser().resolve() for p in explicit_fonts]
        missing = [str(p) for p in resolved if not p.is_file()]
        if missing:
            raise ValueError(f"Explicit font file(s) not found: {', '.join(missing)}")
        return resolved, [], []

    # If an isolated CLI bundle ships its own adjacent font directory and bootstrap was not
    # requested, keep discovery hermetic to those adjacent fonts.
    if repo is None and not allow_download and cli is not None:
        cli_dirs = [cli.parent / "fonts", cli.parent.parent / "share/fonts", cli.parent.parent / "fonts"]
        bundled = [_find_font_file(e["file"], cli_dirs) for e in CJK_SANS_FONTS]
        if all(bundled):
            extra = [_find_font_file(e["file"], cli_dirs) for e in LATIN_PACK_FONTS]
            found_paths = [p for p in bundled if p is not None]
            found_families = ["Noto Sans CJK SC"]
            if all(extra):
                found_paths.extend([p for p in extra if p is not None])
                found_families.extend(["IBM Plex Sans", "IBM Plex Serif", "IBM Plex Mono"])
            return found_paths, found_families, []

    dirs = _font_search_dirs(repo, cli)
    cache_fonts = CACHE_ROOT / "fonts"
    paths: list[Path] = []
    families: list[str] = []
    notes: list[str] = []

    def add_pack(pack: list[dict], required: bool) -> None:
        found: list[Path] = []
        for entry in pack:
            hit = _find_font_file(entry["file"], dirs)
            if hit is None and allow_download:
                try:
                    hit = download_verified(entry["url"], cache_fonts / entry["file"], entry["sha256"]).resolve()
                except (urllib.error.URLError, OSError, ValueError) as exc:
                    if required:
                        raise ValueError(f"Failed to download {entry['file']}: {exc}") from exc
                    notes.append(f"Optional font {entry['file']} unavailable offline ({exc})")
                    return
            if hit is None:
                if required:
                    raise ValueError(
                        f"Font {entry['file']} not found. Rerun with --bootstrap, pass --font, or set SLIDESHUTTLE_FONT_DIR."
                    )
                return
            found.append(hit)
        paths.extend(found)
        for entry in pack:
            if entry["family"] not in families:
                families.append(entry["family"])

    # CJK Sans is the baseline requirement.
    add_pack(CJK_SANS_FONTS, required=True)
    # Latin editorial pairing (IBM Plex Sans / Serif / Mono, ~1.15 MB total).
    add_pack(LATIN_PACK_FONTS, required=False)

    # Optional system CJK Serif (zero download; picked up when present on Linux/macOS).
    cjk_serif_hits = [_find_font_file(fname, dirs) for _, fname in OPTIONAL_SYSTEM_CJK_SERIF]
    if all(cjk_serif_hits):
        paths.extend([p for p in cjk_serif_hits if p is not None])
        families.append("Noto Serif CJK SC")

    return paths, families, notes


def doctor(repo_arg=None, cli_arg=None, explicit_fonts=None, bootstrap=False) -> dict:
    repo = find_repository(repo_arg)
    cli = resolve_cli(repo, cli_arg, allow_download=bootstrap)
    fonts, families, notes = resolve_fonts(repo, cli, explicit_fonts, allow_download=bootstrap)
    version = subprocess.run(
        [str(cli), "--version"], capture_output=True, text=True, timeout=15, check=True
    ).stdout.strip()
    return {
        "cli": str(cli),
        "version": version,
        "repo": str(repo) if repo else None,
        "fonts": [str(p) for p in fonts],
        "fontFamilies": families,
        "notes": notes,
        "languageDoc": str(repo / "docs/LANGUAGE.md") if repo else None,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Check or bootstrap SlideShuttle CLI and curated font packs.")
    parser.add_argument("--repo")
    parser.add_argument("--cli")
    parser.add_argument("--ensure", action="store_true", help="Download missing CLI binary and curated fonts into ~/.cache/slideshuttle")
    args = parser.parse_args()
    try:
        info = doctor(args.repo, args.cli, bootstrap=args.ensure)
        print(json.dumps(info, ensure_ascii=False, indent=2))
        return 0
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        print(json.dumps({"status": "error", "error": str(exc)}, ensure_ascii=False, indent=2), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
