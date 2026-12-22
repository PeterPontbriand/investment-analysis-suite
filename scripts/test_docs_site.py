"""Tests for scripts/docs_site.py, run with ``python3 -m unittest discover scripts``. They need no network."""

from __future__ import annotations

import hashlib
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

import docs_site


def write_site(folder: Path, extra: dict[str, str] | None = None) -> None:
    files = {
        "index.html": '<a href="usage.html#top">Usage</a><link href="style.css"><script src="search.js"></script>',
        "usage.html": '<h1 id="top">Usage</h1><a href="strategies/">Strategies</a>',
        "strategies/index.html": '<a href="../index.html">Home</a>',
        "style.css": "",
        "search.js": "",
        "search-index.json": "[]",
    }
    files.update(extra or {})
    for name, text in files.items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


class VersionTests(unittest.TestCase):
    def test_order(self) -> None:
        self.assertLess(docs_site.version_key("0.2.0a9"), docs_site.version_key("0.2.0a17"))
        self.assertLess(docs_site.version_key("0.2.0a17"), docs_site.version_key("1.0.0rc1"))
        self.assertLess(docs_site.version_key("1.0.0rc1"), docs_site.version_key("1.0.0"))

    def test_docs_expected_from_the_first_release_with_them(self) -> None:
        self.assertFalse(docs_site.has_docs("0.2.0a16"))
        self.assertTrue(docs_site.has_docs("0.2.0a17"))
        self.assertTrue(docs_site.has_docs("1.0.0"))

    def test_unknown_form_is_refused(self) -> None:
        with self.assertRaises(docs_site.DocsError):
            docs_site.version_key("latest")


class CheckTests(unittest.TestCase):
    def test_sound_site(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            write_site(Path(name))
            self.assertEqual(docs_site.check_site(Path(name)), [])

    def test_missing_file_anchor_and_required_file(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            write_site(Path(name), {"usage.html": '<a href="nope.html">x</a><a href="index.html#gone">y</a>'})
            (Path(name) / "search.js").unlink()
            problems = docs_site.check_site(Path(name))
            self.assertIn("search.js is missing", problems)
            self.assertIn("usage.html: nope.html: no such file", problems)
            self.assertIn("usage.html: index.html#gone: no such anchor", problems)

    def test_a_link_out_of_the_folder_is_not_checked(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            write_site(Path(name), {"usage.html": '<h1 id="top"></h1><a href="../">Download</a>'})
            self.assertEqual(docs_site.check_site(Path(name)), [])

    def test_external_links_are_not_checked(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            write_site(Path(name), {"usage.html": '<h1 id="top"></h1><a href="https://example.test/x">x</a>'})
            self.assertEqual(docs_site.check_site(Path(name)), [])


class FetchTests(unittest.TestCase):
    def catalogue(self, folder: Path, version: str, sha256: str | None = None) -> Path:
        files = []
        if sha256 is not None:
            files.append({"name": f"docs-site-{version}.zip", "url": "https://example.test/z.zip", "sha256": sha256})
        path = folder / "catalogue.json"
        path.write_text(
            json.dumps({"programs": [{"id": "engine", "version": version, "files": files}]}), encoding="utf-8"
        )
        return path

    def zipped(self, folder: Path) -> bytes:
        site = folder / "site"
        write_site(site)
        archive = folder / "made.zip"
        with zipfile.ZipFile(archive, "w") as handle:
            for path in sorted(site.rglob("*")):
                if path.is_file():
                    handle.write(path, path.relative_to(site).as_posix())
        return archive.read_bytes()

    def test_an_older_release_gets_a_notice_and_no_pages(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            self.assertFalse(docs_site.fetch(self.catalogue(folder, "0.2.0a15"), folder / "out"))
            self.assertFalse((folder / "out").exists())

    def test_a_release_that_should_hold_the_zip_but_is_not_listed_fails(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            with self.assertRaisesRegex(docs_site.DocsError, "lists no docs-site-0.2.0a17.zip"):
                docs_site.fetch(self.catalogue(folder, "0.2.0a17"), folder / "out")

    def test_a_good_zip_is_unpacked(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            data = self.zipped(folder)
            catalogue = self.catalogue(folder, "0.2.0a17", hashlib.sha256(data).hexdigest())
            with mock.patch.object(docs_site, "download", return_value=data):
                self.assertTrue(docs_site.fetch(catalogue, folder / "out"))
            self.assertTrue((folder / "out" / "index.html").is_file())
            self.assertFalse((folder / "docs-site-0.2.0a17.zip").exists())

    def test_a_wrong_checksum_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            data = self.zipped(folder)
            catalogue = self.catalogue(folder, "0.2.0a17", "0" * 64)
            with mock.patch.object(docs_site, "download", return_value=data):
                with self.assertRaisesRegex(docs_site.DocsError, "does not match its checksum"):
                    docs_site.fetch(catalogue, folder / "out")

    def test_an_unsafe_name_in_the_zip_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            archive = folder / "bad.zip"
            with zipfile.ZipFile(archive, "w") as handle:
                handle.writestr("../escape.txt", "x")
            with self.assertRaisesRegex(docs_site.DocsError, "unsafe name"):
                docs_site.unpack(archive, folder / "out")


if __name__ == "__main__":
    unittest.main()
