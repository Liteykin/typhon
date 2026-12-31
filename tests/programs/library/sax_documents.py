"""What `xml.sax` tells the handlers of a program about a document."""

import io
import os
import sys
import tempfile
import xml.sax
from typing import Callable
from xml.sax import expatreader, handler, saxutils, xmlreader


# Older versions of `expat`, such as the one of macOS, count wrong after one of these.
problems: list[Exception] = []


class Shows(handler.ContentHandler):
    def __init__(self) -> None:
        super().__init__()
        self.place: xmlreader.Locator | None = None

    def show(self, *parts: object) -> None:
        place = self.place
        where = "" if place is None or problems else f"{place.getLineNumber()}:{place.getColumnNumber()}"
        print("  ", where, *[repr(part) if isinstance(part, str) else str(part) for part in parts])

    def setDocumentLocator(self, locator: xmlreader.Locator) -> None:
        self.place = locator
        self.show("locator", type(locator).__name__, locator.getSystemId(), locator.getPublicId())

    def startDocument(self) -> None:
        self.show("start")

    def endDocument(self) -> None:
        self.show("end")

    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None:
        self.show("space", prefix, uri)

    def endPrefixMapping(self, prefix: str | None) -> None:
        self.show("no space", prefix)

    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        self.show("open", name, type(attrs).__name__, attrs.items(), len(attrs), "x" in attrs, attrs.get("x"))

    def endElement(self, name: str) -> None:
        self.show("close", name)

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: xmlreader.AttributesNSImpl
    ) -> None:
        self.show("open", name, qname, type(attrs).__name__, attrs.items(), attrs.getQNames())

    def endElementNS(self, name: tuple[str | None, str], qname: str | None) -> None:
        self.show("close", name, qname)

    def characters(self, content: str) -> None:
        self.show("text", content if len(content) < 40 else str(len(content)))

    def ignorableWhitespace(self, whitespace: str) -> None:
        self.show("space", whitespace)

    def processingInstruction(self, target: str, data: str) -> None:
        self.show("instruction", target, data)

    def skippedEntity(self, name: str) -> None:
        self.show("skipped", name)


class Forgives(handler.ErrorHandler):
    def error(self, exception: Exception) -> None:
        print("error", exception)

    def fatalError(self, exception: Exception) -> None:
        problems.append(exception)
        print("fatal", type(exception).__name__)
        if isinstance(exception, xml.sax.SAXParseException):
            print("  ", exception.getMessage(), repr(exception.getException())[:20])
            print("  ", exception.getSystemId(), exception.getPublicId())

    def warning(self, exception: Exception) -> None:
        print("warning", exception)


class Notes(handler.DTDHandler):
    def notationDecl(self, name: str, publicId: str | None, systemId: str | None) -> None:
        print("   notation", name, publicId, systemId)

    def unparsedEntityDecl(self, name: str, publicId: str | None, systemId: str | None, ndata: str) -> None:
        print("   unparsed", name, publicId, systemId, ndata)


class Words(handler.LexicalHandler):
    def comment(self, content: str) -> None:
        print("   comment", repr(content))

    def startDTD(self, name: str, public_id: str | None, system_id: str | None) -> None:
        print("   doctype", name, public_id, system_id)

    def endDTD(self) -> None:
        print("   doctype ends")

    def startCDATA(self) -> None:
        print("   cdata")

    def endCDATA(self) -> None:
        print("   cdata ends")


class Stops(handler.ContentHandler):
    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        raise ValueError(f"stop at {name}")


class Tries(handler.ContentHandler):
    def __init__(self, parser: xmlreader.XMLReader) -> None:
        super().__init__()
        self.parser = parser

    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        attempt(lambda: self.parser.setFeature(handler.feature_namespaces, True))


class Pieces:
    """A stream that says what happens to it."""

    def __init__(self, data: str) -> None:
        self.data = data

    def read(self, size: int = -1) -> str:
        print("   read", size)
        data, self.data = self.data[:size], self.data[size:]
        return data

    def close(self) -> None:
        print("   closed")


def attempt(what: Callable[[], object]) -> None:
    try:
        print("result", what())
    except (xml.sax.SAXException, KeyError, ValueError, NotImplementedError, TypeError, AttributeError) as error:
        print(type(error).__name__, error, error.args)


HEAD = """<?xml version='1.0'?><!DOCTYPE a PUBLIC 'pp' 'ss' [<!ENTITY x 'y'><!ENTITY e SYSTEM 'e.xml'>
<!NOTATION n PUBLIC 'np' 'n'><!NOTATION m PUBLIC 'np'><!ENTITY u PUBLIC 'up' 'u' NDATA n>]>"""
BODY = """<a xmlns='u' xmlns:p='q' p:z='1' x='2'>t&x;&amp;<b/><!--c--><p:c><?p d e?>
<![CDATA[x]]>&e;</p:c></a>"""
DOCUMENTS = [
    HEAD + BODY,
    BODY,
    "<a>\n<b></a>",
    "",
    "<a/><b/>",
    "<a>&x;</a><b>",
    "<!DOCTYPE a SYSTEM 'x'><a>&foo;</a>",
    "<a>" + "xy" * 5000 + "é</a>\n",
    "<a x='1' x='2'/>",
    "<a xmlns:p=''/>",
    "<p:a/>",
]


def documents() -> None:
    for document in DOCUMENTS:
        print(document[:60])
        attempt(lambda: xml.sax.parseString(document, Shows()))
        attempt(lambda: xml.sax.parseString(document.encode(), Shows(), Forgives()))
        problems.clear()
        parser = xml.sax.make_parser()
        parser.setFeature(handler.feature_namespaces, True)
        parser.setProperty(handler.property_lexical_handler, Words())
        parser.setDTDHandler(Notes())
        parser.setContentHandler(Shows())
        attempt(lambda: parser.parse(io.StringIO(document)))


def sources() -> None:
    source = xmlreader.InputSource("system")
    source.setPublicId("public")
    source.setByteStream(io.BytesIO("<a>é</a>".encode("latin-1")))
    source.setEncoding("latin-1")
    print(source.getSystemId(), source.getPublicId(), source.getEncoding(), source.getCharacterStream() is None)
    parser = xml.sax.make_parser()
    parser.setContentHandler(Shows())
    attempt(lambda: parser.parse(source))
    source = xmlreader.InputSource("system")
    source.setCharacterStream(io.StringIO("<a>1&x;</a>"))
    attempt(lambda: xml.sax.parse(source, Shows()))
    attempt(lambda: xml.sax.parse(Pieces("<a>x</a>"), Shows()))
    attempt(lambda: xml.sax.parse(Pieces("<a>x</b>"), Shows()))
    attempt(lambda: xml.sax.parse(Pieces("<a>x</b>"), Shows(), Forgives()))
    attempt(lambda: xml.sax.parse("nosuch.xml", Shows()))
    attempt(lambda: xml.sax.parse("", Shows()))
    attempt(lambda: xml.sax.parse(xmlreader.InputSource(), Shows()))
    # CPython leaves files open after an error, and then Windows keeps their folder.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        os.chdir(folder)
        with open("some.xml", "w") as file:
            file.write("<a>\n<b></a>")
        attempt(lambda: xml.sax.parse("some.xml", Shows()))
        with open("some.xml") as file:
            attempt(lambda: xml.sax.parse(file, Shows()))
            print(file.closed)
        with open("some.xml", "rb") as binary:
            attempt(lambda: xml.sax.parse(binary, Shows(), Forgives()))
            print(binary.closed)
        os.mkdir("inner")
        ready = saxutils.prepare_input_source("../some.xml", "inner/base.xml")
        print(ready.getSystemId(), ready.getByteStream() is None)
        print(saxutils.prepare_input_source(io.StringIO("x")).getSystemId())
        os.chdir("/")
    parser.setContentHandler(Stops())
    attempt(lambda: parser.parse(io.StringIO("<a/>")))
    parser.setContentHandler(Shows())
    attempt(lambda: parser.parse(io.StringIO("<a/>")))


def pieces() -> None:
    parser = xml.sax.make_parser()
    parser.setErrorHandler(Forgives())
    parser.setContentHandler(Shows())
    print(parser.getLineNumber(), parser.getColumnNumber(), parser.getSystemId(), parser.getPublicId())
    for piece in ("<a>", "\nx", "y&lt;z\n</a>"):
        parser.feed(piece)
        print(parser.getLineNumber(), parser.getColumnNumber())
    parser.close()
    print(parser.getLineNumber(), parser.getColumnNumber())
    for piece in ("<a>", "</b>", "x", "\ny"):
        parser.feed(piece)
        print(len(problems))
    parser.close()
    parser.feed("<r")
    parser.reset()
    parser.feed(b"<?xml version='1.0' encoding='latin-1'?><a>\xe9")
    parser.flush()
    parser.feed(b"</a>", True)
    parser.close()
    parser.close()


def settings() -> None:
    parser = expatreader.create_parser()
    names = handler.all_features + ["other"]
    for name in names:
        print(name)
        attempt(lambda: parser.getFeature(name))
        attempt(lambda: parser.setFeature(name, True))
        attempt(lambda: parser.getFeature(name))
        attempt(lambda: parser.setFeature(name, False))
    for name in handler.all_properties + ["other"]:
        print(name)
        attempt(lambda: parser.getProperty(name))
        attempt(lambda: parser.setProperty(name, None))
    attempt(lambda: parser.setLocale("en"))
    print(type(parser.getContentHandler()).__name__, type(parser.getDTDHandler()).__name__)
    print(type(parser.getErrorHandler()).__name__, type(parser.getEntityResolver()).__name__)
    print(parser.getEntityResolver().resolveEntity("p", "s") == "s", xml.sax.default_parser_list)
    print(type(xml.sax.make_parser(["xml.sax.expatreader"])).__name__)

    parser.setContentHandler(Tries(parser))
    parser.parse(io.StringIO("<a/>"))
    reader = xmlreader.XMLReader()
    attempt(lambda: reader.parse("x"))
    attempt(lambda: reader.getFeature("x"))
    attempt(lambda: reader.setFeature("x", 1))
    attempt(lambda: reader.getProperty("x"))
    attempt(lambda: reader.setProperty("x", 1))
    attempt(lambda: reader.setLocale("x"))
    more = xmlreader.IncrementalParser()
    attempt(lambda: more.feed("x"))
    attempt(lambda: more.close())
    attempt(lambda: more.reset())
    attempt(lambda: more.parse(io.StringIO("x")))


def values() -> None:
    plain = xmlreader.AttributesImpl({"x": "1", "y": "2"})
    print(plain["x"], plain.getLength(), plain.getType("x"), plain.getValue("x"), plain.getValueByQName("y"))
    print(plain.getNameByQName("x"), plain.getQNameByName("y"), plain.getNames(), plain.getQNames())
    print(plain.keys(), plain.values(), plain.get("z"), plain.get("z", "5"), plain.copy().items(), dict(plain))
    attempt(lambda: plain["q"])
    attempt(lambda: plain.getValue("q"))
    attempt(lambda: plain.getNameByQName("q"))
    attempt(lambda: plain.getQNameByName("q"))
    named = xmlreader.AttributesNSImpl(
        {("u", "x"): "1", (None, "y"): "2"}, {("u", "x"): "p:x", (None, "y"): "y"}
    )
    print(len(named), named["u", "x"], named.getType(("u", "x")), named.getValue(("u", "x")))
    print(named.getValueByQName("p:x"), named.getNameByQName("p:x"), named.getQNameByName(("u", "x")))
    print(named.getNames(), named.getQNames(), named.values(), named.get((None, "q")), ("u", "x") in named)
    attempt(lambda: named.getValueByQName("q"))
    try:
        print(named.getQNameByName(("a", "b")))
    except KeyError as error:
        print(error)
    place = xmlreader.Locator()
    print(place.getColumnNumber(), place.getLineNumber(), place.getPublicId(), place.getSystemId())
    problem = xml.sax.SAXException("m", ValueError("v"))
    print(problem, problem.getMessage(), repr(problem.getException()), problem.args, repr(problem))
    parsing = xml.sax.SAXParseException("m", None, place)
    print(parsing, parsing.args, parsing.getLineNumber(), isinstance(parsing, xml.sax.SAXException))
    print(xml.sax.SAXReaderNotAvailable("z").getMessage(), xml.sax.SAXNotSupportedException("y"))


documents()
sources()
pieces()
settings()
values()
