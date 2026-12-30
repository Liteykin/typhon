"""Web pages: their names for characters, and what a parser finds in them."""

import html
import sys
from html.entities import codepoint2name, entitydefs, html5, name2codepoint
from html.parser import HTMLParser

print(len(html5), list(html5)[:6], html5["amp"], html5["NotEqualTilde;"] == "\u2242\u0338", "nosuch;" in html5)
print(len(name2codepoint), name2codepoint["euro"], codepoint2name[8364], entitydefs["copy"], list(codepoint2name)[:4])
for text in ("&lt;b&gt; &amp;amp; &copy", "&#65;&#x41;&#X41 &#128;&#0;&#xD800;", "&notit; &nosuch; &", "none", "&#1;&#x110000;|"):
    print(ascii(html.unescape(text)), html.escape(text), html.unescape(html.escape(text)) == text)


class Links(HTMLParser):
    """Collects the links of a page with their texts."""

    def __init__(self) -> None:
        super().__init__()
        self.found: list[tuple[str, str]] = []
        self.target: str | None = None
        self.text: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag == "a":
            self.target = dict(attrs).get("href")
            self.text = []

    def handle_data(self, data: str) -> None:
        if self.target is not None:
            self.text.append(data)

    def handle_endtag(self, tag: str) -> None:
        if tag == "a" and self.target is not None:
            self.found.append((self.target, "".join(self.text)))
            self.target = None


PAGE = """<!DOCTYPE html>
<html><head><title>A &amp; B <b></title>
<script>if (a < b && c) { x("</p>"); }</script></head>
<!-- a <b>remark</b> -->
<body class=main data-x='1 "2"' hidden>
<p>See <a href="/one?a=1&amp;b=2">the <i>first</i></a>, <A HREF=two>second</A><br/>
and <a name="x">none</a> &#8364;5 &lt;6</p>
<?php echo 1 ?><![CDATA[data]]></body></html>
"""
links = Links()
links.feed(PAGE * len(sys.argv))
links.close()
print(links.found, links.getpos())


class Everything(HTMLParser):
    """Shows each part."""

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        print("start", tag, attrs, self.get_starttag_text(), self.getpos())

    def handle_endtag(self, tag: str) -> None:
        print("end", tag, self.getpos())

    def handle_startendtag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        print("both", tag, attrs)

    def handle_data(self, data: str) -> None:
        print("data", repr(data))

    def handle_comment(self, data: str) -> None:
        print("comment", repr(data))

    def handle_decl(self, decl: str) -> None:
        print("declaration", repr(decl))

    def handle_pi(self, data: str) -> None:
        print("instruction", repr(data))

    def handle_entityref(self, name: str) -> None:
        print("name", name, chr(name2codepoint[name]))

    def handle_charref(self, name: str) -> None:
        print("number", name)

    def unknown_decl(self, data: str) -> None:
        print("unknown", repr(data))


for converts in (True, False):
    parser = Everything(convert_charrefs=converts)
    parser.feed(PAGE)
    parser.close()
parser = Everything(scripting=len(sys.argv) > 0)
for piece in ("<noscript><b>", "</b></nos", "cript><p", " a='", "b'>x &am", "p; y</p", "><br", "/><!-- never", " ends"):
    parser.feed(piece)
    print(repr(parser.rawdata), parser.getpos())
parser.close()
parser.reset()
parser.feed("<i>again")
print(parser.lasttag, parser.CDATA_CONTENT_ELEMENTS, parser.RCDATA_CONTENT_ELEMENTS, parser.getpos())
HTMLParser().feed("<p>nothing happens</p>")
