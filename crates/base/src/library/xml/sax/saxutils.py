# Writes XML, and passes what one reader finds to another.
import sys
from builtins.sax_sources import AttributesImpl, AttributesNSImpl, InputSource, Locator, _Stream, _ready
from codecs import StreamWriter
from io import TextIOBase
from typing import Protocol, StrPath
from xml.sax.handler import ContentHandler, DTDHandler, EntityResolver, ErrorHandler
from xml.sax.xmlreader import XMLReader

class _WritesBytes(Protocol):
    def write(self, data: bytes, /) -> object: ...

def _replaced(text: str, others: dict[str, str]) -> str:
    for old, new in others.items():
        text = text.replace(old, new)
    return text

def escape(data: str, entities: dict[str, str] = {}) -> str:
    return _replaced(data.replace("&", "&amp;").replace(">", "&gt;").replace("<", "&lt;"), entities)

def unescape(data: str, entities: dict[str, str] = {}) -> str:
    return _replaced(data.replace("&gt;", ">").replace("&lt;", "<"), entities).replace("&amp;", "&")

def quoteattr(data: str, entities: dict[str, str] = {}) -> str:
    data = escape(data, {**entities, "\n": "&#10;", "\r": "&#13;", "\t": "&#9;"})
    if '"' not in data:
        return f'"{data}"'
    if "'" not in data:
        return f"'{data}'"
    data = data.replace('"', "&quot;")
    return f'"{data}"'

class XMLGenerator(ContentHandler):
    def __init__(
        self, out: TextIOBase | StreamWriter | _WritesBytes | None = None, encoding: str = "iso-8859-1",
        short_empty_elements: bool = False,
    ) -> None:
        super().__init__()
        self._text_out: TextIOBase | None = None
        self._coded_out: StreamWriter | None = None
        self._bytes_out: _WritesBytes | None = None
        if out is None:
            self._text_out = sys.stdout
        elif isinstance(out, TextIOBase):
            self._text_out = out
        elif isinstance(out, StreamWriter):
            self._coded_out = out
        else:
            self._bytes_out = out
        self._encoding = encoding
        # What an encoding writes first of all, and only once.
        self._mark = 0
        self._is_short = short_empty_elements
        self._is_open = False
        self._current: dict[str | None, str | None] = {}
        self._outer: list[dict[str | None, str | None]] = [self._current]
        self._new: list[tuple[str | None, str | None]] = []

    def _write(self, text: str) -> None:
        if self._text_out is not None:
            self._text_out.write(text)
        elif self._coded_out is not None:
            self._coded_out.write(text)
        elif self._bytes_out is not None and text:
            self._bytes_out.write(text.encode(self._encoding, "xmlcharrefreplace")[self._mark:])
            self._mark = len("".encode(self._encoding))

    def _qname(self, name: tuple[str | None, str]) -> str:
        space, local = name
        if not space:
            return local
        if space == "http://www.w3.org/XML/1998/namespace":
            return "xml:" + local
        prefix = self._current[space]
        return f"{prefix}:{local}" if prefix else local

    def _finish_pending_start_element(self, endElement: bool = False) -> None:
        if self._is_open:
            self._write(">")
            self._is_open = False

    def _opened(self) -> None:
        if self._is_short:
            self._is_open = True
        else:
            self._write(">")

    def startDocument(self) -> None:
        self._write(f'<?xml version="1.0" encoding="{self._encoding}"?>\n')

    def endDocument(self) -> None:
        if self._text_out is not None:
            self._text_out.flush()

    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None:
        self._outer.append(self._current.copy())
        self._current[uri] = prefix
        self._new.append((prefix, uri))

    def endPrefixMapping(self, prefix: str | None) -> None:
        self._current = self._outer[-1]
        self._outer.pop()

    def startElement(self, name: str, attrs: AttributesImpl) -> None:
        self._finish_pending_start_element()
        self._write("<" + name)
        for key, value in attrs.items():
            self._write(f" {key}={quoteattr(value)}")
        self._opened()

    def startElement(self, name: str, attrs: dict[str, str]) -> None:
        self.startElement(name, AttributesImpl(attrs))

    def endElement(self, name: str) -> None:
        if self._is_open:
            self._write("/>")
            self._is_open = False
        else:
            self._write(f"</{name}>")

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: AttributesNSImpl,
    ) -> None:
        self._finish_pending_start_element()
        self._write("<" + self._qname(name))
        for prefix, uri in self._new:
            self._write(f' xmlns:{prefix}="{uri}"' if prefix else f' xmlns="{uri}"')
        self._new = []
        for key, value in attrs.items():
            self._write(f" {self._qname(key)}={quoteattr(value)}")
        self._opened()

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: dict[tuple[str | None, str], str],
    ) -> None:
        self.startElementNS(name, qname, AttributesNSImpl(attrs, {}))

    def endElementNS(self, name: tuple[str | None, str], qname: str | None) -> None:
        self.endElement(self._qname(name))

    def characters(self, content: str) -> None:
        if content:
            self._finish_pending_start_element()
            self._write(escape(content))

    def ignorableWhitespace(self, content: str) -> None:
        if content:
            self._finish_pending_start_element()
            self._write(content)

    def processingInstruction(self, target: str, data: str) -> None:
        self._finish_pending_start_element()
        self._write(f"<?{target} {data}?>")

class XMLFilterBase(XMLReader, ContentHandler, DTDHandler, EntityResolver, ErrorHandler):
    def __init__(self, parent: XMLReader | None = None) -> None:
        XMLReader.__init__(self)
        ContentHandler.__init__(self)
        self._parent = parent

    def error(self, exception: Exception) -> None:
        self._err_handler.error(exception)

    def fatalError(self, exception: Exception) -> None:
        self._err_handler.fatalError(exception)

    def warning(self, exception: Exception) -> None:
        self._err_handler.warning(exception)

    def setDocumentLocator(self, locator: Locator) -> None:
        self._locator = locator
        self._cont_handler.setDocumentLocator(locator)

    def startDocument(self) -> None:
        self._cont_handler.startDocument()

    def endDocument(self) -> None:
        self._cont_handler.endDocument()

    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None:
        self._cont_handler.startPrefixMapping(prefix, uri)

    def endPrefixMapping(self, prefix: str | None) -> None:
        self._cont_handler.endPrefixMapping(prefix)

    def startElement(self, name: str, attrs: AttributesImpl) -> None:
        self._cont_handler.startElement(name, attrs)

    def endElement(self, name: str) -> None:
        self._cont_handler.endElement(name)

    def startElementNS(
        self, name: tuple[str | None, str], qname: str | None, attrs: AttributesNSImpl,
    ) -> None:
        self._cont_handler.startElementNS(name, qname, attrs)

    def endElementNS(self, name: tuple[str | None, str], qname: str | None) -> None:
        self._cont_handler.endElementNS(name, qname)

    def characters(self, content: str) -> None:
        self._cont_handler.characters(content)

    def ignorableWhitespace(self, chars: str) -> None:
        self._cont_handler.ignorableWhitespace(chars)

    def processingInstruction(self, target: str, data: str) -> None:
        self._cont_handler.processingInstruction(target, data)

    def skippedEntity(self, name: str) -> None:
        self._cont_handler.skippedEntity(name)

    def notationDecl(self, name: str, publicId: str | None, systemId: str | None) -> None:
        self._dtd_handler.notationDecl(name, publicId, systemId)

    def unparsedEntityDecl(self, name: str, publicId: str | None, systemId: str | None, ndata: str) -> None:
        self._dtd_handler.unparsedEntityDecl(name, publicId, systemId, ndata)

    def resolveEntity(self, publicId: str | None, systemId: str | None) -> str | InputSource:
        return self._ent_handler.resolveEntity(publicId, systemId)

    def _above(self, method: str) -> XMLReader:
        parent = self._parent
        if parent is None:
            raise AttributeError(f"'NoneType' object has no attribute '{method}'")
        return parent

    def parse(self, source: StrPath | _Stream | InputSource) -> None:
        parent = self._above("setContentHandler")
        parent.setContentHandler(self)
        parent.setErrorHandler(self)
        parent.setEntityResolver(self)
        parent.setDTDHandler(self)
        parent.parse(source)

    def setLocale(self, locale: str) -> None:
        self._above("setLocale").setLocale(locale)

    def getFeature(self, name: str) -> object:
        return self._above("getFeature").getFeature(name)

    def setFeature(self, name: str, state: object) -> None:
        self._above("setFeature").setFeature(name, state)

    def getProperty(self, name: str) -> object:
        return self._above("getProperty").getProperty(name)

    def setProperty(self, name: str, value: object) -> None:
        self._above("setProperty").setProperty(name, value)

    def getParent(self) -> XMLReader | None:
        return self._parent

    def setParent(self, parent: XMLReader | None) -> None:
        self._parent = parent

def prepare_input_source(source: StrPath | _Stream | InputSource, base: str = "") -> InputSource:
    return _ready(source, base)
