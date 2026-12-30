import html
import sys
from html.entities import html5
from html.parser import HTMLParser
from random import Random

numbers = Random(int(sys.argv[1]))
NAMES = list(html5)
PARTS = [
    "<", ">", "</", "/>", "/", "<!", "<!--", "-->", "--!>", "--", "-", "!", "<?", "?>", "<![CDATA[", "]]>", "]", "<!DOCTYPE html>", "<!doctype ",
    "<p>", "</p>", "<P Class=a>", "<br/>", "<br />", "<a href='x&amp;y=1&copy=2&lt'>", '<a b="1"c>', "<a b = c d>", "<img src=/a/b/>", "<a =x>",
    "<script>", "</script>", "</SCRIPT >", "<style>", "</style>", "</scripts>", "<title>", "</title>", "<textarea>", "</textarea>", "<noscript>",
    "</noscript>", "<xmp>", "</xmp>", "<plaintext>", "<iframe a=1>", "</iframe>", "<title/>", "&", "&#", "&#x", "&#65;", "&#6", "&#7", "&#x4", "&#x41", "&#0;", "&#150;",
    "&amp;", "&amp", "&lt", "&notit;", "&not", "&nosuch;", "&a.b", ";", "#", "=", "'", '"', " ", "\n", "\t", "\r", "\f", "a", "b1", "é", "x y", "Ab", "0", "\x0b", "€",
]


class Shown(HTMLParser):
    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        print("start", repr(tag), attrs, repr(self.get_starttag_text()), self.getpos())

    def handle_endtag(self, tag: str) -> None:
        print("end", repr(tag), self.getpos())

    def handle_data(self, data: str) -> None:
        print("data", repr(data), self.getpos())

    def handle_comment(self, data: str) -> None:
        print("comment", repr(data), self.getpos())

    def handle_decl(self, decl: str) -> None:
        print("declaration", repr(decl), self.getpos())

    def handle_pi(self, data: str) -> None:
        print("instruction", repr(data), self.getpos())

    def handle_charref(self, name: str) -> None:
        print("number", repr(name), self.getpos())

    def handle_entityref(self, name: str) -> None:
        print("name", repr(name), self.getpos())

    def unknown_decl(self, data: str) -> None:
        print("unknown", repr(data), self.getpos())


class Whole(Shown):
    def handle_startendtag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        print("both", repr(tag), attrs, self.getpos())


for _ in range(1500):
    parts = [numbers.choice(PARTS) for _ in range(numbers.randrange(1, 14))]
    text = "".join(parts)
    print("==", repr(text))
    print(repr(html.unescape(text)))
    converts, scripting = numbers.random() < 0.6, numbers.random() < 0.3
    parser = numbers.choice([Shown, Whole])(convert_charrefs=converts, scripting=scripting)
    if numbers.random() < 0.4:
        parser.feed(text)
    else:
        at = 0
        while at < len(text):
            size = numbers.randrange(1, 9)
            parser.feed(text[at : at + size])
            at += size
            print(repr(parser.rawdata), parser.getpos())
    print(repr(parser.rawdata))
    parser.close()
    print(repr(parser.rawdata), parser.getpos(), repr(parser.lasttag), parser.cdata_elem)

for _ in range(600):
    name = numbers.choice(NAMES)[: numbers.choice([99, 99, 4, 6])]
    text = "&" + name + numbers.choice(["", ";", "x", "=", " ", "1;", "&", "é"])
    parser = Shown()
    parser.feed(f"<a b='{text}' c={text}>")
    print("==", repr(text), repr(html.unescape(text)))
