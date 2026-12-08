#!/usr/bin/env python3
"""Generate built-in icon-pack blobs + Rust index/const modules.

Reads pinned upstream checkouts from PLAINUI_ICON_UPSTREAM (default:
%TEMP%/opencode/icon-upstream/<pack>) and writes:
  crates/plainui/assets/icons/<pack>.blob       concatenated SVG bytes
  crates/plainui/src/icon_packs/<pack>.rs       index table + typed consts
  crates/plainui/assets/licenses/<pack>.txt     upstream license text
  crates/plainui/assets/icons/manifest.json     provenance (commits, counts)

Deterministic: entries sorted by (style, name); re-running with the
same upstream checkouts produces byte-identical output.
Run `git clone --depth 1 --filter=blob:none --sparse` per upstream
first (see ICONS.md maintainer workflow), then this script.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
UPSTREAM = Path(os.environ.get(
    "PLAINUI_ICON_UPSTREAM",
    str(Path(os.environ.get("TEMP", "/tmp")) / "opencode" / "icon-upstream"),
))
OUT_BLOBS = REPO / "crates/plainui/assets/icons"
OUT_MODULES = REPO / "crates/plainui/src/icon_packs"
OUT_LICENSES = REPO / "crates/plainui/assets/licenses"

RESERVED = {
    "type", "match", "box", "crate", "self", "Self", "super", "move",
    "ref", "where", "async", "await", "dyn", "abstract", "become",
    "do", "final", "macro", "override", "priv", "typeof", "unsized",
    "virtual", "yield", "try",
}


def pascal(name: str) -> str:
    parts = [p for p in re.split(r"[^A-Za-z0-9]+", name) if p]
    ident = "".join(p[:1].upper() + p[1:] for p in parts)
    if not ident:
        ident = "Icon"
    if ident[0].isdigit():
        ident = "Icon" + ident
    if ident in RESERVED:
        ident = ident + "Icon"
    return ident


def dedupe(idents):
    seen = {}
    out = []
    for ident, payload in idents:
        base = ident
        n = 2
        while ident in seen:
            ident = f"{base}{n}"
            n += 1
        seen[ident] = True
        out.append((ident, payload))
    return out


def read_svg(path: Path) -> bytes:
    return path.read_bytes()


def collect_flat(pack_dir: Path, style: str):
    return [
        (style, p.stem, read_svg(p))
        for p in sorted(pack_dir.glob("*.svg"))
    ]


def collect_subdirs(root: Path, style_map):
    entries = []
    for dirname, style in style_map.items():
        directory = root / dirname
        if directory.is_dir():
            entries += collect_flat(directory, style)
    return entries


# Each collector: upstream root -> list[(style, name, svg_bytes, const_name_hint)]
def collect_lucide(root: Path):
    return [(s, n, b) for s, n, b in collect_flat(root / "icons", "regular")]


def collect_tabler(root: Path):
    return collect_subdirs(root / "icons", {"outline": "outline", "filled": "filled"})


def collect_phosphor(root: Path):
    return collect_subdirs(root / "assets", {w: w for w in
        ["thin", "light", "regular", "bold", "fill", "duotone"]})


def collect_fluent(root: Path):
    entries = []
    assets = root / "assets"
    for svg_path in sorted(assets.glob("*/SVG/*.svg")):
        m = re.match(r"ic_fluent_(.+)_24_(regular|filled)\.svg$", svg_path.name)
        if m:
            entries.append((m.group(2), m.group(1), read_svg(svg_path)))
    return entries


def collect_heroicons(root: Path):
    entries = []
    for style, rel in [("outline", "optimized/24/outline"),
                       ("solid", "optimized/24/solid"),
                       ("solid-20", "optimized/20/solid")]:
        entries += collect_flat(root / rel, style)
    return entries


def collect_iconoir(root: Path):
    return collect_subdirs(root / "icons", {"regular": "regular", "solid": "solid"})


def collect_bootstrap(root: Path):
    return [(s, n, b) for s, n, b in collect_flat(root / "icons", "regular")]


def collect_radix(root: Path):
    entries = []
    zip_path = root / "radix-icons.zip"
    with zipfile.ZipFile(zip_path) as z:
        for name in sorted(z.namelist()):
            if name.endswith(".svg"):
                entries.append(("regular", Path(name).stem, z.read(name)))
    return entries


def collect_material(root: Path):
    # symbols/web/<name>/materialsymbols<styles>/<name>_wght400grad0fill0_24px.svg
    # (fill0 only; variable-font fill axis is not a static style here)
    entries = []
    web = root / "symbols" / "web"
    style_dirs = {
        "materialsymbolsoutlined": "outlined",
        "materialsymbolsrounded": "rounded",
        "materialsymbolssharp": "sharp",
    }
    if not web.is_dir():
        return entries
    for symbol_dir in sorted(web.iterdir()):
        if not symbol_dir.is_dir():
            continue
        name = symbol_dir.name
        for dirname, style in style_dirs.items():
            container = symbol_dir / dirname
            if not container.is_dir():
                continue
            preferred = container / f"{name}_24px.svg"
            fallback = container / f"{name}_wght400grad0fill0_24px.svg"
            candidate = preferred if preferred.exists() else (
                fallback if fallback.exists() else None)
            if candidate is None:
                matches = sorted(container.glob(f"{name}_wght400*_24px.svg"))
                candidate = matches[0] if matches else None
            if candidate is not None:
                entries.append((style, name, read_svg(candidate)))
    return entries


PACKS = [
    # pack, collector, rust module, const wrapper type, styles doc order
    ("lucide", collect_lucide, "lucide", None),
    ("tabler", collect_tabler, "tabler", None),
    ("phosphor", collect_phosphor, "phosphor", "PhosphorIcon"),
    ("fluent", collect_fluent, "fluent", "FluentIcon"),
    ("heroicons", collect_heroicons, "heroicons", "HeroIcon"),
    ("material", collect_material, "material", "MaterialIcon"),
    ("iconoir", collect_iconoir, "iconoir", None),
    ("bootstrap", collect_bootstrap, "bootstrap", None),
    ("radix", collect_radix, "radix", None),
]

LICENSE_FILES = {
    "lucide": "LICENSE", "tabler": "LICENSE", "phosphor": "LICENSE",
    "fluent": "LICENSE", "heroicons": "LICENSE", "material": "LICENSE",
    "iconoir": "LICENSE", "bootstrap": "LICENSE", "radix": "LICENSE",
}
LICENSE_ID = {
    "lucide": "ISC", "tabler": "MIT", "phosphor": "MIT", "fluent": "MIT",
    "heroicons": "MIT", "material": "Apache-2.0", "iconoir": "MIT",
    "bootstrap": "MIT", "radix": "MIT",
}
UPSTREAM_URL = {
    "lucide": "https://github.com/lucide-icons/lucide",
    "tabler": "https://github.com/tabler/tabler-icons",
    "phosphor": "https://github.com/phosphor-icons/core",
    "fluent": "https://github.com/microsoft/fluentui-system-icons",
    "heroicons": "https://github.com/tailwindlabs/heroicons",
    "material": "https://github.com/google/material-design-icons",
    "iconoir": "https://github.com/iconoir-icons/iconoir",
    "bootstrap": "https://github.com/twbs/icons",
    "radix": "https://github.com/radix-ui/icons",
}


GIT = shutil.which("git") or "git"
if sys.platform == "win32" and GIT.lower().endswith(".cmd"):
    _candidate = Path(r"C:\Program Files\Git\bin\git.exe")
    if _candidate.exists():
        GIT = str(_candidate)


def git_head(path: Path) -> str:
    try:
        return subprocess.run(
            [GIT, "-C", str(path), "rev-parse", "HEAD"],
            capture_output=True, text=True, check=True).stdout.strip()
    except Exception:
        return "unknown"


def rust_str(text: str) -> str:
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main() -> int:
    only = sys.argv[1:] or None
    OUT_BLOBS.mkdir(parents=True, exist_ok=True)
    OUT_MODULES.mkdir(parents=True, exist_ok=True)
    OUT_LICENSES.mkdir(parents=True, exist_ok=True)
    manifest = {}
    for pack, collector, module, wrapper in PACKS:
        if only and pack not in only:
            continue
        root = UPSTREAM / pack
        if pack == "material":
            root = UPSTREAM / "material"
        if not root.exists():
            print(f"{pack}: upstream checkout missing at {root}, skipping")
            continue
        entries = collector(root)
        entries.sort(key=lambda e: (e[0], e[1]))
        blob = bytearray()
        index = []
        consts = []
        for style, name, data in entries:
            key = f"{style}/{name}"
            index.append((key, len(blob), len(data)))
            blob += data
            consts.append((pascal(name), (name, style)))
        consts = dedupe(consts)
        blob_name = f"{pack}.blob"
        (OUT_BLOBS / blob_name).write_bytes(bytes(blob))
        styles = sorted({style for style, _, _ in entries})
        lines = [
            "// @generated by scripts/generate_icon_packs.py - do not edit.",
            f"// {pack} icons (pinned upstream: {UPSTREAM_URL[pack]}, license: {LICENSE_ID[pack]}).",
            "",
            f"pub const BLOB: &[u8] = include_bytes!(\"../../assets/icons/{blob_name}\");",
            "",
            "/// (key `<style>/<name>`, byte offset, byte length), sorted by key.",
            "pub const INDEX: &[(&str, u32, u32)] = &[",
        ]
        for key, offset, length in index:
            lines.append(f"    ({rust_str(key)}, {offset}, {length}),")
        lines += [
            "];",
            "",
            "/// Distinct icon names (sorted; metadata only).",
            "pub const NAMES: &[&str] = &[",
        ]
        for distinct_name in sorted({name for _, name, _ in entries}):
            lines.append(f"    {rust_str(distinct_name)},")
        lines += [
            "];",
            "",
            f"pub const META: super::IconPackMeta = super::IconPackMeta {{",
            f"    pack: super::IconPack::{pack.capitalize() if pack != 'material' else 'Material'},",
            f"    upstream: {rust_str(UPSTREAM_URL[pack])},",
            f"    license_id: {rust_str(LICENSE_ID[pack])},",
            f"    icon_count: {len(entries)},",
            f"    styles: &[{', '.join(rust_str(s) for s in styles)}],",
            "};",
            "",
        ]
        for ident, (name, style) in consts:
            if wrapper:
                lines.append(
                    f"pub const {ident}: super::{wrapper} = super::{wrapper}("
                    f"super::PackIcon::new(super::IconPack::{pack.capitalize() if pack != 'material' else 'Material'}, "
                    f"{rust_str(name)}, {rust_str(style)}));")
            else:
                lines.append(
                    f"pub const {ident}: super::PackIcon = super::PackIcon::new("
                    f"super::IconPack::{pack.capitalize() if pack != 'material' else 'Material'}, "
                    f"{rust_str(name)}, {rust_str(style)});")
        (OUT_MODULES / f"{module}.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")
        # Resolve the upstream license text robustly: pinned checkouts
        # differ in whether the file is at the repository root, named
        # LICENSE.md, or only reachable through git history (Fluent).
        # Never write an empty license silently (this previously
        # produced 0-byte heroicons/radix files): fail loudly instead.
        license_text = ""
        lic_candidates = [LICENSE_FILES[pack], "LICENSE", "LICENSE.md",
                          "LICENSE.txt", "COPYING", "LICENSE-MIT"]
        seen = set()
        for cand in lic_candidates:
            if cand in seen:
                continue
            seen.add(cand)
            lic_path = root / cand
            if lic_path.exists():
                license_text = lic_path.read_text(errors="replace")
                break
        if not license_text:
            for cand in lic_candidates:
                got = subprocess.run(
                    [GIT, "-C", str(root), "show", f"HEAD:{cand}"],
                    capture_output=True, text=True)
                if got.returncode == 0 and got.stdout.strip():
                    license_text = got.stdout
                    break
        if not license_text.strip():
            raise SystemExit(
                f"{pack}: no license text found under {root} "
                f"(tried {lic_candidates}); refusing to write an empty "
                "license file")
        (OUT_LICENSES / f"{pack}.txt").write_text(license_text, encoding="utf-8")
        manifest[pack] = {
            "upstream": UPSTREAM_URL[pack],
            "commit": git_head(root),
            "license": LICENSE_ID[pack],
            "icons": len(entries),
            "styles": styles,
            "blob_bytes": len(blob),
        }
        print(f"{pack}: {len(entries)} icons, {len(blob)} blob bytes, styles={styles}")
    # Fluent NOTICE (third-party notices) also preserved.
    fluent_root = UPSTREAM / "fluent"
    if fluent_root.exists() and (not only or "fluent" in only):
        notice = subprocess.run(
            [GIT, "-C", str(fluent_root), "show", "HEAD:NOTICE"],
            capture_output=True, text=True).stdout
        if notice:
            (OUT_LICENSES / "fluent-notice.txt").write_text(notice, encoding="utf-8")
    manifest_path = OUT_BLOBS / "manifest.json"
    existing = {}
    if manifest_path.exists():
        try:
            existing = json.loads(manifest_path.read_text())
        except Exception:
            existing = {}
    existing.update(manifest)
    manifest_path.write_text(json.dumps(existing, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print("manifest:", manifest_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
