#!/usr/bin/env python3
"""Regenerate the GitHub Pages sources under docs/ from the canonical
Markdown sources (owner-run; deployment needs explicit approval).

What it does:
1. Checks/copies the canonical public Markdown guides into docs/
   (rewriting `.dev/docs/...` links to plain filenames and warning
   about any internal-document links that cannot resolve on the site).
   Canonical sources are:
   - repository-root project files (README is excluded because
     docs/README.md is hand-maintained); and
   - category guides under docs/<category>/*.md.
2. Regenerates the component table rows in docs/components.html
   from crates/plainui/src/platform/metadata.rs (single source of truth —
   no hand-duplicated lists).
3. Leaves docs/index.html and docs/assets/style.css untouched
   (hand-maintained landing/branding).

Usage:  python scripts/generate_pages.py [--check]
--check only reports drift (exit 1 when docs/ is stale) and
writes nothing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"

# Canonical public sources. Root README.md is the repository front
# page; docs/README.md is the hand-maintained Pages maintainer
# readme and is never overwritten. Topic guides live only under
# docs/<category>/; there are no generated copies at docs root.
ROOT_GUIDES = sorted(
    p.relative_to(ROOT).as_posix()
    for p in ROOT.glob("*.md")
    if p.name != "README.md"
)
CATEGORY_GUIDES = sorted(
    p.relative_to(ROOT).as_posix()
    for p in DOCS.glob("*/*.md")
)
GUIDES = sorted(ROOT_GUIDES + CATEGORY_GUIDES)

ENTRY_RE = re.compile(
    r'entry\(\s*"([^"]+)",\s*"([^"]+)",\s*[^,]+,\s*(?:true|false),\s*(?:true|false),\s*(?:true|false),\s*"([^"]+)",\s*"([^"]+)",\s*"((?:[^"\\]|\\.)*)"'
)


def metadata_rows() -> list[str]:
    src = (ROOT / "crates/plainui/src/platform/metadata.rs").read_text(encoding="utf-8")
    rows = []
    for name, _module, docs, category, description in ENTRY_RE.findall(src):
        desc = description.replace("&", "&amp;").replace("<", "&lt;")
        rows.append(
            f'      <tr><td><strong>{name}</strong></td>'
            f'<td><span class="badge">{category}</span></td>'
            f'<td><a href="{docs}">{docs}</a></td>'
            f'<td><span class="desc">{desc}</span></td></tr>'
        )
    return rows


def rewrite_links(text: str) -> tuple[str, list[str]]:
    warnings = []
    # Internal docs are not published: point `.dev/docs/...` links
    # at the bare filename and warn (they will 404 until the owner
    # either publishes them or removes the link).
    def repl(match: re.Match) -> str:
        target = match.group(1)
        warnings.append(target)
        return f"]({target})"

    text = re.sub(r"\]\(\.dev/docs/(?:[^/)]+/)?([^)]+)\)", repl, text)
    return text, warnings


def main() -> int:
    check_only = "--check" in sys.argv[1:]
    problems: list[str] = []

    # 1. Canonical guides are already in their docs/ locations
    # (repository root files are copied to docs root; category
    # guides are canonical there). --check still verifies them.
    expected = {}
    for rel in GUIDES:
        source = ROOT / rel
        target_path = Path(rel)
        if "/" not in rel:
            # root guide copied into docs root
            dest_rel = "docs/" + rel
            expected[rel] = dest_rel
        else:
            # docs/<category>/<name>.md is canonical in place
            dest_rel = rel
            expected[rel] = dest_rel

    for rel, dest_rel in expected.items():
        source = ROOT / rel
        target = ROOT / dest_rel
        if not source.exists():
            problems.append(f"missing source: {rel}")
            continue
        text = source.read_text(encoding="utf-8")
        text, warnings = rewrite_links(text)
        for warning in warnings:
            print(f"warning: {rel} links to internal doc {warning} (not published)")
        if check_only:
            if target.resolve() != source.resolve() and (
                not target.exists() or target.read_text(encoding="utf-8") != text
            ):
                problems.append(f"stale copy: {dest_rel}")
        else:
            if target.resolve() != source.resolve():
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text, encoding="utf-8")
                print(f"copied {rel} -> {dest_rel}")
            else:
                print(f"current {rel}")

    # Stale generated copies at docs root (other than the
    # hand-maintained maintainer README) are drift.
    expected_root_copies = {
        rel.rsplit("/", 1)[-1]
        for rel in GUIDES
        if "/" not in rel
    } | {"README.md"}
    for existing in sorted(DOCS.glob("*.md")):
        if existing.name not in expected_root_copies:
            problems.append(f"stale generated copy: docs/{existing.name}")

    # 2. Regenerate component rows.
    rows = metadata_rows()
    components = DOCS / "components.html"
    html = components.read_text(encoding="utf-8")
    new_tbody = "    <tbody>\n" + "\n".join(rows) + "\n    </tbody>"
    regenerated = re.sub(r"    <tbody>.*?</tbody>", new_tbody, html, flags=re.S)
    if regenerated == html and not check_only:
        print(f"components.html already current ({len(rows)} rows)")
    elif check_only:
        if regenerated != html:
            problems.append("stale table: docs/components.html")
    else:
        components.write_text(regenerated, encoding="utf-8")
        print(f"regenerated docs/components.html ({len(rows)} rows)")

    if check_only and problems:
        print("DRIFT:")
        for problem in problems:
            print(f"  - {problem}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
