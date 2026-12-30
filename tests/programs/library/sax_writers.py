"""Writing XML with `xml.sax.saxutils`, and filters between a reader and a handler."""

import codecs
import io
import os
import tempfile
import xml.sax
from typing import Callable
from xml.sax import handler, saxutils, xmlreader
from xml.sax.saxutils import XMLGenerator, escape, quoteattr, unescape


class Sink:
    def write(self, data: bytes) -> None:
        print("sink", data)


class Loud(saxutils.XMLFilterBase):
    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        super().startElement(name.upper(), attrs)

    def characters(self, content: str) -> None:
        super().characters(content * 2)


class Twice(XMLGenerator):
    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        super().startElement(name * 2, attrs)
        self.characters(f"[{len(attrs)}]")


def attempt(what: Callable[[], object]) -> None:
    try:
        print("result", what())
    except (xml.sax.SAXException, KeyError, IndexError, AttributeError) as error:
        print(type(error).__name__, error)


def write(generator: XMLGenerator) -> None:
    generator.startDocument()
    generator.startElement("a", {"x": '1<"', "y": "é"})
    generator.characters("t<&>é")
    generator.characters("")
    generator.ignorableWhitespace("  ")
    generator.startElement("b", {})
    generator.endElement("b")
    generator.startElement("c", xmlreader.AttributesImpl({"z": "\n\t'\""}))
    generator.processingInstruction("p", "d")
    generator.endElement("c")
    generator.endElement("a")
    generator.endDocument()


def generators() -> None:
    for is_short in (False, True):
        text = io.StringIO()
        write(XMLGenerator(text, "utf-8", is_short))
        print(text.getvalue())
        for encoding in ("utf-8", "ascii", "utf-16", "latin-1", "utf-8-sig"):
            data = io.BytesIO()
            write(XMLGenerator(data, encoding, short_empty_elements=is_short))
            print(data.getvalue())
    write(XMLGenerator(Sink(), "ascii"))
    write(XMLGenerator())
    print()
    data = io.BytesIO()
    write(XMLGenerator(codecs.getwriter("utf-8")(data), "utf-8"))
    print(data.getvalue())
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "out.xml")
        with open(path, "w", encoding="utf-8") as file:
            write(XMLGenerator(file, "utf-8"))
        with open(path, "rb") as binary:
            print(binary.read())
        with open(path, "wb") as target:
            write(XMLGenerator(target))
        with open(path, "rb") as binary:
            print(binary.read())


def spaces() -> None:
    text = io.StringIO()
    generator = XMLGenerator(text, short_empty_elements=True)
    generator.startPrefixMapping("p", "u")
    generator.startPrefixMapping(None, "v")
    generator.startElementNS(("u", "a"), None, {("v", "b"): "1", (None, "c"): "2"})
    generator.startElementNS((None, "a"), "q", xmlreader.AttributesNSImpl({}, {}))
    generator.endElementNS((None, "a"), "q")
    generator.endPrefixMapping("p")
    attempt(lambda: generator.endElementNS(("u", "a"), None))
    attempt(lambda: generator.endElementNS(("w", "a"), None))
    generator.endPrefixMapping(None)
    attempt(lambda: generator.endPrefixMapping("z"))
    attempt(lambda: generator.endPrefixMapping("z"))
    print(text.getvalue())
    document = "<a xmlns='u' xmlns:p='q' x='1' p:y='2'>é<p:b/>&lt;<c xml:lang='x' xmlns:p='r' p:z='3'/></a>"
    data = io.BytesIO()
    parser = xml.sax.make_parser()
    parser.setFeature(handler.feature_namespaces, True)
    parser.setContentHandler(XMLGenerator(data, "us-ascii", True))
    parser.parse(io.StringIO(document))
    print(data.getvalue())
    data = io.BytesIO()
    xml.sax.parseString(document, XMLGenerator(data, "latin-1"))
    print(data.getvalue())


def filters() -> None:
    one = Loud(xml.sax.make_parser())
    one.setContentHandler(XMLGenerator())
    one.parse(io.StringIO("<a x='1'>t<b/><?p d?></a>"))
    print()
    two = Loud(one)
    two.setContentHandler(Twice())
    two.parse(io.StringIO("<a x='1'>t<b/></a>"))
    print()
    print(type(two.getParent()).__name__, two.getFeature(handler.feature_namespaces))
    one.setFeature(handler.feature_namespaces, 1)
    print(two.getFeature(handler.feature_namespaces))
    attempt(lambda: two.parse(io.StringIO("<a>")))
    attempt(lambda: two.getProperty("some"))
    attempt(lambda: two.setProperty("some", 1))
    attempt(lambda: two.setLocale("some"))
    attempt(lambda: Loud().parse("x"))
    alone = Loud()
    print(alone.getParent() is None)
    alone.setParent(one)
    print(alone.getParent() is one)


def texts() -> None:
    for text in ("<a>&\"'", "a\n\t\r<", "a'b", 'a"b', "a'b\"c", "", "&lt;&amp;lt;&gt;&quot;", "é"):
        print(repr(escape(text)), repr(unescape(text)), quoteattr(text))
        print(escape(text, {"a": "&A;", "b": "&B;"}), unescape(text, {"&quot;": '"'}), quoteattr(text, {"a": "&A;"}))


generators()
spaces()
filters()
texts()
xml.sax.parseString("<a x='1'>t<b/></a>", Twice(), None)
print()
