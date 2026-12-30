"""`html.parser`: every kind of part, whole and in pieces, closed and unclosed, with references read or told."""

import html
from html.parser import HTMLParser


class Told(HTMLParser):
    """Writes down each part."""

    def __init__(self, reads: bool, scripting: bool = False) -> None:
        super().__init__(convert_charrefs=reads, scripting=scripting)
        self.parts: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        self.parts.append(f"<{tag} {attrs} {self.get_starttag_text()!r}>")

    def handle_endtag(self, tag: str) -> None:
        self.parts.append(f"</{tag}>")

    def handle_data(self, data: str) -> None:
        self.parts.append(repr(data))

    def handle_entityref(self, name: str) -> None:
        self.parts.append(f"&{name}")

    def handle_charref(self, name: str) -> None:
        self.parts.append(f"&#{name}")

    def handle_comment(self, data: str) -> None:
        self.parts.append(f"comment {data!r}")

    def handle_decl(self, decl: str) -> None:
        self.parts.append(f"declaration {decl!r}")

    def handle_pi(self, data: str) -> None:
        self.parts.append(f"instruction {data!r}")

    def unknown_decl(self, data: str) -> None:
        self.parts.append(f"unknown {data!r}")


def told(text: str, reads: bool, step: int) -> str:
    """The parts before and after the end, and the place that is reached."""
    page = Told(reads)
    for at in range(0, len(text), step):
        page.feed(text[at:at + step])
    before, place = " ".join(page.parts), page.getpos()
    page.parts.clear()
    page.close()
    return f"{before} {place} | {' '.join(page.parts)} {page.getpos()}"


for text in (
    "a<b>c</b>d", "<a href='x&amp;y' b=\"1 > 2\" c=d&lt; e F>", "<br/><br /><br a/><br a=/>", "<p a = 'b' c= d e =f =g>", "<p a='b'c>", "<p\na\n=\n'x'>\nend",
    "<a title=\"&copy &copy=1 &copy; &nosuch; &#65; &#x42 &# &a1; & x &notit; &not\">", "<a b='c", "<a b", "<a b=c", "<a", "<a/", "<", "a <", "< b", "<1>", "</", "</>", "</1>x", "</ a>", "</b", "</b c='>'>", "</B\n>",
    "&", "&a", "& b", "&amp", "&amp;", "&amp b", "&lt;b&gt;", "&#", "&#x", "&#1", "&#65", "&#65;", "&#65a", "&#65a;", "&#x41", "&#x41;", "&#x41g", "&#a", "&#xg", "&#b;", "&no-such.name", "&a-b", "&a.b;c", "&a-", "x&y z&", "a&#10b&#xg;",
    "<!-- a -->b", "<!---->", "<!-->", "<!--->", "<!--a--!>b", "<!-- a", "<!-- a-", "<!-- a--", "<!-- a--!", "<!--a--b-->", "<!", "<!-", "<!a>", "<!a", "<!doctype html>", "<!DOCTYPE a [ b ]>", "<!doctype", "<!doctypehtml",
    "<![CDATA[a]b]]>c", "<![CDATA[a", "<![if x]>", "<![a", "<?a b?>c", "<?a", "<?", "<?>",
    "<script>a</b>&lt;<!-- c --></script>&lt;", "<script>a</script", "<script>a</scripty></SCRIPT >b", "<script>&amp;", "<style>a</style/>", "<script/>a", "<plaintext>a</plaintext>&lt;<b>", "<xmp><b></xmp><b>",
    "<title>a&lt;<b></title><b>", "<textarea>a&amp</textarea>", "<title>&lt", "<title>a&lt;</title", "<title></title>", "<TITLE>&#65;</Title\n>x", "<title>&", "<title>a</",
    "\u00e4\u20ac<\u00e4>&\u00e4;", "<\u0131>", "<a\u00e4 \u00c4='\u00d6'>", "a\r\nb\rc\n\n<b>\nd", "<noscript><b></noscript>",
):
    answers = [told(text, reads, step) for reads in (True, False) for step in (1, 3, 1000)]
    print(repr(text))
    for answer in dict.fromkeys(answers):
        print("  ", [number for number, other in enumerate(answers) if other == answer], answer)

print("== a page that is used again")
page = Told(True, scripting=True)
print(page.convert_charrefs, page.scripting, page.rawdata == "", page.lasttag, page.cdata_elem, page.get_starttag_text(), page.CDATA_CONTENT_ELEMENTS, page.RCDATA_CONTENT_ELEMENTS)
page.feed("<noscript><b>&lt;</noscript><p>\n x")
print(page.parts, page.getpos(), page.lasttag, page.cdata_elem)
page.feed("<script>var")
print(page.rawdata, page.cdata_elem, page.lasttag)
page.reset()
page.feed("<b>")
page.close()
print(page.parts[-3:], page.getpos(), page.rawdata == "")
silent = HTMLParser()
silent.feed("<!doctype a><a><b/>&lt;x</a><!-- c --><?d><![CDATA[e]]>")
silent.close()
plain = HTMLParser(convert_charrefs=False)
plain.feed("&lt;&#65;x")
plain.close()
print(silent.getpos(), plain.getpos())

print("== texts")
for text in (
    "&lt;&gt &amp;amp; &quot;&#39;", "&#0; &#128; &#x81; &#xd800; &#x110000; &#1114112; &#11; &#x1f600;", "&notit; &notin; &no &copy2 &;", "&#; &#x; &#xz &#9999999999;", "&NotEqualTilde; &fjlig;",
    "nothing", "&" + "a" * 40, "&#1; &#x7f; &#xfffe; &#13; &#x80 &#159;",
):
    print(ascii(html.unescape(text)))
print(html.escape("<a b=\"c\" d='e'>&amp;"), html.escape("\"'<", quote=False))
