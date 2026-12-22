#!/usr/bin/env python3
"""Fetch and check the documentation website for the suite's GitHub Pages site.

The Investment Analysis Engine's release holds the pages as ``docs-site-<version>.zip``. The catalogue lists every
file of the Engine release with its address and checksum, the zip included, and the catalogue is signed. The catalogue
therefore names both the Engine version that the installer installs and the zip that describes it.

``fetch --catalogue <file> --out <folder>`` downloads the catalogue's documentation zip, checks it against the
catalogue's checksum, and unpacks it into ``<folder>`` (a folder that does not exist yet or is empty). It then runs
the checks of ``check``. An Engine release before ``FIRST_VERSION_WITH_DOCS`` holds no zip, so for those versions the
command prints a notice and writes nothing. For a later release a missing zip is an error.

``check <folder>`` fails when a page links to a file or an anchor that is not in the folder (a link that leaves the
folder, such as the one to the download page, is not checked), or when ``index.html`` or
``search-index.json`` is missing.

The commands use the standard library only.
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
import urllib.error
import urllib.request
import zipfile
from html.parser import HTMLParser
from pathlib import Path
from typing import Sequence
from urllib.parse import unquote, urlsplit

FIRST_VERSION_WITH_DOCS = "0.2.0a17"
"""The first Engine release whose files include the documentation zip."""
REQUIRED_FILES = ("index.html", "search-index.json", "style.css", "search.js")
VERSION = re.compile(r"^(\d+)\.(\d+)\.(\d+)(?:(a|b|rc)(\d+))?$")
KIND_ORDER = {"a": 0, "b": 1, "rc": 2, "": 3}
TIMEOUT_SECONDS = 60


class DocsError(Exception):
    """A check or a download failed; the message is the one line shown."""


def version_key(version: str) -> tuple[int, int, int, int, int]:
    """Return a sort key for the version forms the Engine uses: ``0.2.0a17``, ``1.0.0rc1`` and ``1.0.0``."""
    match = VERSION.fullmatch(version)
    if match is None:
        raise DocsError(f"the version {version!r} is not in a form this script knows")
    major, minor, patch, kind, number = match.groups()
    return (int(major), int(minor), int(patch), KIND_ORDER[kind or ""], int(number or 0))


def engine_program(catalogue: Path) -> dict[str, object]:
    """Return the ``engine`` program of the catalogue."""
    try:
        data = json.loads(catalogue.read_text(encoding="utf-8"))
        for program in data["programs"]:
            if program["id"] == "engine":
                return dict(program)
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise DocsError(f"cannot read the Engine program from {catalogue}: {error}") from error
    raise DocsError(f"{catalogue} lists no engine program")


def docs_file(program: dict[str, object], version: str) -> tuple[str, str] | None:
    """Return the address and checksum of the documentation zip in the program's files, or None."""
    name = f"docs-site-{version}.zip"
    files = program.get("files")
    if not isinstance(files, list):
        raise DocsError("the engine program lists no files")
    for entry in files:
        if isinstance(entry, dict) and entry.get("name") == name:
            return str(entry["url"]), str(entry["sha256"]).lower()
    return None


def has_docs(version: str) -> bool:
    """Return True when the Engine release of ``version`` is expected to hold the documentation zip."""
    return version_key(version) >= version_key(FIRST_VERSION_WITH_DOCS)


def download(url: str) -> bytes:
    """Return the bytes at ``url``."""
    try:
        with urllib.request.urlopen(url, timeout=TIMEOUT_SECONDS) as response:  # noqa: S310 - a fixed https address
            return bytes(response.read())
    except (urllib.error.URLError, TimeoutError) as error:
        raise DocsError(f"cannot download {url}: {error}") from error


def unpack(archive: Path, out: Path) -> None:
    """Unpack the zip into ``out``; refuse a name that would leave the folder."""
    out.mkdir(parents=True, exist_ok=True)
    root = out.resolve()
    with zipfile.ZipFile(archive) as handle:
        for info in handle.infolist():
            target = (root / info.filename).resolve()
            if root not in target.parents:
                raise DocsError(f"the zip holds an unsafe name: {info.filename!r}")
        handle.extractall(root)


class Page(HTMLParser):
    """Collects the identifiers and the links of one HTML page."""

    def __init__(self) -> None:
        super().__init__()
        self.ids: set[str] = set()
        self.links: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        for name, value in attrs:
            if value is None:
                continue
            if name == "id":
                self.ids.add(value)
            elif (tag, name) in {("a", "href"), ("link", "href"), ("script", "src"), ("img", "src")}:
                self.links.append(value)


def check_site(folder: Path) -> list[str]:
    """Return one line for each problem in the built site; an empty list means the site is sound."""
    root = folder.resolve()
    problems = [f"{name} is missing" for name in REQUIRED_FILES if not (folder / name).is_file()]
    pages = {path: parse(path) for path in sorted(folder.rglob("*.html"))}
    for path, page in pages.items():
        for link in page.links:
            parts = urlsplit(link)
            if parts.scheme or parts.netloc:
                continue
            target = path if not parts.path else (path.parent / unquote(parts.path)).resolve()
            if root not in (target, *target.parents):
                continue  # a link to the rest of the Pages site, such as the download page; the Suite's own checks cover it
            if target.is_dir():
                target = target / "index.html"
            where = f"{path.relative_to(folder)}: {link}"
            if not target.is_file():
                problems.append(f"{where}: no such file")
            elif parts.fragment and target.suffix == ".html":
                known = pages.get(target) or parse(target)
                if unquote(parts.fragment) not in known.ids:
                    problems.append(f"{where}: no such anchor")
    return problems


def parse(path: Path) -> Page:
    """Parse one HTML file."""
    page = Page()
    page.feed(path.read_text(encoding="utf-8"))
    return page


def fetch(catalogue: Path, out: Path) -> bool:
    """Download and unpack the pages of the catalogue's Engine release. Return False when it holds none."""
    program = engine_program(catalogue)
    version = str(program["version"])
    listed = docs_file(program, version)
    if listed is None:
        if has_docs(version):
            raise DocsError(f"the catalogue lists no docs-site-{version}.zip for Engine {version}")
        sys.stdout.write(
            f"docs_site: Engine {version} holds no documentation zip (the first release with one is "
            f"{FIRST_VERSION_WITH_DOCS}); the site gets no /docs/ pages.\n"
        )
        return False
    url, expected = listed
    if out.exists() and any(out.iterdir()):
        raise DocsError(f"{out} is not empty")
    data = download(url)
    if hashlib.sha256(data).hexdigest() != expected:
        raise DocsError(f"docs-site-{version}.zip does not match its checksum in the catalogue")
    archive = out.parent / f"docs-site-{version}.zip"
    out.parent.mkdir(parents=True, exist_ok=True)
    archive.write_bytes(data)
    try:
        unpack(archive, out)
    finally:
        archive.unlink()
    problems = check_site(out)
    if problems:
        raise DocsError("the documentation site has problems:\n" + "\n".join(problems))
    sys.stdout.write(f"docs_site: unpacked and checked the pages of Engine {version} into {out}\n")
    return True


def main(argv: Sequence[str] | None = None) -> int:
    """Run one command; return 0 on success and 1 after printing the problem."""
    args = list(sys.argv[1:] if argv is None else argv)
    try:
        if len(args) == 5 and args[0] == "fetch" and args[1] == "--catalogue" and args[3] == "--out":
            fetch(Path(args[2]), Path(args[4]))
        elif len(args) == 2 and args[0] == "check":
            problems = check_site(Path(args[1]))
            if problems:
                raise DocsError("\n".join(problems))
            sys.stdout.write("docs_site: the site is sound\n")
        else:
            raise DocsError("usage: docs_site.py fetch --catalogue <file> --out <folder> | check <folder>")
    except DocsError as error:
        sys.stderr.write(f"docs_site: {error}\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
