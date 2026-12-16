#!/usr/bin/env python3
"""Check that every relative Markdown link and anchor in this repository resolves."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINK = re.compile(r"\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
HEAD = re.compile(r"^#{1,6}\s+(.*)$", re.M)
# Folders that hold installed packages or build output, not this repository's documents.
SKIPPED = {".git", "node_modules", "target", "dist"}


def slug(heading: str) -> str:
    text = re.sub(r"[`*_]", "", heading).strip().lower()
    text = re.sub(r"[^\w\s-]", "", text)
    return re.sub(r"\s", "-", text)


def anchors(path: Path) -> set[str]:
    return {slug(m.group(1)) for m in HEAD.finditer(path.read_text(encoding="utf-8"))}


def main() -> int:
    errors: list[str] = []
    for md in sorted(ROOT.rglob("*.md")):
        if SKIPPED.intersection(md.relative_to(ROOT).parts):
            continue
        for match in LINK.finditer(md.read_text(encoding="utf-8")):
            url = match.group(1)
            if re.match(r"^(https?:|mailto:)", url):
                continue
            target, _, anchor = url.partition("#")
            dest = md if not target else (md.parent / target).resolve()
            rel = md.relative_to(ROOT)
            if not dest.exists():
                errors.append(f"{rel}: missing target {url}")
            elif anchor and dest.suffix == ".md" and anchor not in anchors(dest):
                errors.append(f"{rel}: missing anchor {url}")
    for error in errors:
        print(error)
    print(f"{len(errors)} problem(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
