"""Tests that the website is whole and needs no other server: `python3 tests/support/test_website.py`."""

import re
import unittest
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent.parent.parent
SITE = ROOT / "website"
ADDRESS = "https://liteykin.github.io/typhon/"
SOURCE = "https://github.com/Liteykin/typhon/blob/main/"
RAW = "https://raw.githubusercontent.com/Liteykin/typhon/main/"


class Page(HTMLParser):
    def __init__(self, path: Path) -> None:
        super().__init__()
        self.names: set[str] = set()
        self.links: list[str] = []  # what a reader can follow
        self.parts: list[str] = []  # what the browser loads by itself
        self.base = ""
        self.feed(path.read_text())

    def handle_starttag(self, tag: str, attributes: list[tuple[str, str | None]]) -> None:
        has = {name: value or "" for name, value in attributes}
        if "id" in has:
            self.names.add(has["id"])
        if tag == "a" or has.get("rel") == "canonical":
            self.links.append(has["href"])
        elif tag == "meta" and has.get("content", "").startswith("https:"):
            self.links.append(has["content"])
        elif tag == "base":
            self.base = has["href"]
        else:
            self.parts += [has[name] for name in ("href", "src") if name in has]


PAGES = {path.name: Page(path) for path in SITE.glob("*.html")}


class Website(unittest.TestCase):
    def test_links_lead_somewhere(self) -> None:
        for name, page in PAGES.items():
            for link in page.links:
                with self.subTest(page=name, link=link):
                    if link.startswith(SOURCE):
                        self.assertTrue((ROOT / link.removeprefix(SOURCE)).is_file())
                        continue
                    path, _, place = link.removeprefix(ADDRESS).partition("#")
                    if urlsplit(path).scheme:
                        continue
                    target = name if link.startswith("#") else path.removeprefix("./") or "index.html"
                    self.assertTrue((SITE / target).is_file())
                    if place:
                        self.assertIn(place, PAGES[target].names)

    def test_page_for_wrong_addresses_works_at_any_depth(self) -> None:
        self.assertEqual(PAGES["404.html"].base, urlsplit(ADDRESS).path)

    def test_commands_name_files_that_exist(self) -> None:
        for path in re.findall(re.escape(RAW) + r"([\w./-]+)", (SITE / "index.html").read_text()):
            with self.subTest(path=path):
                self.assertTrue((ROOT / path).is_file())

    def test_pages_load_only_their_own_files(self) -> None:
        for name, page in PAGES.items():
            for part in page.parts:
                with self.subTest(page=name, part=part):
                    self.assertTrue((SITE / part).is_file())

    def test_scripts_and_styles_load_only_their_own_files(self) -> None:
        for path in [*SITE.glob("scripts/*.js"), *SITE.glob("styles/*.css")]:
            text = path.read_text()
            with self.subTest(file=path.name):
                self.assertNotRegex(text, r"https?:|[\"'(]//")
            for part in re.findall(r"from \"(.+?)\"|url\(\"?(.+?)\"?\)", text):
                with self.subTest(file=path.name, part=part):
                    self.assertTrue((path.parent / "".join(part)).is_file())
            for part in re.findall(r"fetch\(\"(.+?)\"", text):
                # An address in a script starts at the page.
                with self.subTest(file=path.name, part=part):
                    self.assertTrue((SITE / part).is_file())


if __name__ == "__main__":
    unittest.main()
