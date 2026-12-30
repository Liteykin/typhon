"""Handlers of `xml.sax` as they are, a filter that hands everything on, and nodes that a program makes by itself."""

import io
import xml.sax
from collections.abc import Callable
from xml.dom import pulldom
from xml.sax import handler, saxutils, xmlreader

DOCUMENT = """<!DOCTYPE a PUBLIC "p" "s" [
<!NOTATION n SYSTEM "x"><!ENTITY picture SYSTEM "y" NDATA n><!ENTITY own "of <b>its</b> own">
<!ELEMENT a (b*)>]>
<!--c--><a xmlns="u" xmlns:p="v" p:k="1"> <b><![CDATA[x]]>&own;&other;</b> <?t d?></a>"""


def said(name: str, run: Callable[[], object]) -> None:
    try:
        print(f"{name}: {run()!r}")
    except (xml.sax.SAXException, AttributeError, IndexError, TypeError, ValueError) as error:
        print(f"{name}: {type(error).__name__} {error}")


class Tells(handler.ContentHandler, handler.DTDHandler, handler.EntityResolver, handler.ErrorHandler):
    def __init__(self) -> None:
        super().__init__()
        self.told: list[str] = []

    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None:
        self.told.append(f"space {prefix} {uri}")

    def endPrefixMapping(self, prefix: str | None) -> None:
        self.told.append(f"no space {prefix}")

    def startElement(self, name: str, attrs: xmlreader.AttributesImpl) -> None:
        self.told.append(f"open {name} {attrs.items()}")

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: xmlreader.AttributesNSImpl
    ) -> None:
        self.told.append(f"open {name} {qname} {attrs.items()}")

    def endElementNS(self, name: tuple[str | None, str], qname: str | None) -> None:
        self.told.append(f"close {name} {qname}")

    def ignorableWhitespace(self, whitespace: str) -> None:
        self.told.append(f"white {whitespace!r}")

    def skippedEntity(self, name: str) -> None:
        self.told.append(f"skipped {name}")

    def notationDecl(self, name: str, publicId: str | None, systemId: str | None) -> None:
        self.told.append(f"notation {name} {publicId} {systemId}")

    def unparsedEntityDecl(self, name: str, publicId: str | None, systemId: str | None, ndata: str) -> None:
        self.told.append(f"unparsed {name} {publicId} {systemId} {ndata}")

    def resolveEntity(self, publicId: str | None, systemId: str | None) -> str:
        self.told.append(f"resolve {publicId} {systemId}")
        return "nowhere"

    def warning(self, exception: Exception) -> None:
        self.told.append(f"warning {exception}")

    def error(self, exception: Exception) -> None:
        self.told.append(f"error {exception}")


def read_with(content: handler.ContentHandler, spaces: bool, words: handler.LexicalHandler | None = None) -> None:
    parser = xml.sax.make_parser()
    parser.setFeature(handler.feature_namespaces, spaces)
    parser.setContentHandler(content)
    if words is not None:
        parser.setProperty(handler.property_lexical_handler, words)
    parser.parse(io.StringIO(DOCUMENT))


for spaces in (False, True):
    said("quiet", lambda: read_with(handler.ContentHandler(), spaces, handler.LexicalHandler()))
    tells = Tells()
    said("told", lambda: read_with(tells, spaces))
    print(tells.told)
    tells = Tells()
    through = saxutils.XMLFilterBase(xml.sax.make_parser())
    through.setFeature(handler.feature_namespaces, spaces)
    through.setContentHandler(tells)
    through.setDTDHandler(tells)
    through.setErrorHandler(tells)
    said("through a filter", lambda: through.parse(io.StringIO(DOCUMENT)))
    print(tells.told)

print("== called by hand")
tells = Tells()
through = saxutils.XMLFilterBase()
through.setContentHandler(tells)
through.setEntityResolver(tells)
through.setErrorHandler(tells)
problem = xml.sax.SAXException("told")
through.warning(problem)
through.error(problem)
through.ignorableWhitespace(" ")
through.skippedEntity("e")
print(through.resolveEntity("p", "s") == "nowhere", tells.told)
quiet = handler.ErrorHandler()
quiet.warning(problem)
said("error", lambda: quiet.error(problem))
nothing = handler.ContentHandler()
nothing.ignorableWhitespace(" ")
nothing.skippedEntity("e")

print("== nodes by hand")


def nodes(builder: pulldom.PullDOM, early: bool) -> str:
    builder.startDocument()
    if early:
        builder.comment("early")
        builder.processingInstruction("t", "early")
    builder.startElement("a", xmlreader.AttributesImpl({"k": "1"}))
    builder.characters("text")
    builder.ignorableWhitespace("  ")
    builder.comment("late")
    builder.processingInstruction("t", "late")
    builder.endElement("a")
    builder.endDocument()
    document = builder.document
    found = "" if document is None else document.toxml()
    builder.clear()
    return f"{found} {builder.document is None}"


for early in (False, True):
    said("nodes", lambda: nodes(pulldom.PullDOM(), early))
    said("in the document", lambda: nodes(pulldom.SAX2DOM(), early))
said("text before all", lambda: pulldom.PullDOM().characters("a"))
said("no document", lambda: pulldom.PullDOM().endDocument())
stream = pulldom.parseString("<a><b/></a>")
print([event for event, _ in stream])
stream.clear()
said("cleared", lambda: stream.getEvent())
errors = pulldom.ErrorHandler()
errors.warning(problem)
said("error", lambda: errors.error(problem))
said("fatal", lambda: errors.fatalError(problem))
