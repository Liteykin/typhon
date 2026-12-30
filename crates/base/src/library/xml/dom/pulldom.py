# Later: PullDOM.elementStack PullDOM.firstEvent PullDOM.lastEvent PullDOM.pending_events
# Later: SAX2DOM.elementStack SAX2DOM.firstEvent SAX2DOM.lastEvent SAX2DOM.pending_events
# Hands out the nodes of a document while it is being read.
from builtins.dom import DOMImplementation, Document, Element, Node, ProcessingInstruction, Text, _implementation
from io import StringIO, open
from typing import Protocol, Self, StrPath
from builtins.sax_sources import AttributesImpl, AttributesNSImpl, Locator
from xml.sax.expatreader import ExpatParser
from xml.sax.handler import ContentHandler, feature_namespaces

START_ELEMENT = "START_ELEMENT"
END_ELEMENT = "END_ELEMENT"
COMMENT = "COMMENT"
START_DOCUMENT = "START_DOCUMENT"
END_DOCUMENT = "END_DOCUMENT"
PROCESSING_INSTRUCTION = "PROCESSING_INSTRUCTION"
IGNORABLE_WHITESPACE = "IGNORABLE_WHITESPACE"
CHARACTERS = "CHARACTERS"
default_bufsize = 16364

_XMLNS = "http://www.w3.org/2000/xmlns/"

class _Source(Protocol):
    def read(self, size: int = -1, /) -> str | bytes: ...

class PullDOM(ContentHandler):
    document: Document | None = None

    def __init__(self, documentFactory: DOMImplementation | None = None) -> None:
        super().__init__()
        self.documentFactory = documentFactory
        self._waiting: list[tuple[str, Node]] = []
        self._at = 0
        # The elements that are open, below the document.
        self._open: list[Node] = []
        # What comes before the first element, which makes the document.
        self._early: list[tuple[str, str, str]] = []
        self._scopes: list[dict[str, str | None]] = [{"http://www.w3.org/XML/1998/namespace": "xml"}]
        self._new_spaces: list[tuple[str | None, str]] = []

    def _next_event(self) -> tuple[str, Node] | None:
        if self._at == len(self._waiting):
            self._waiting.clear()
            self._at = 0
            return None
        self._at += 1
        return self._waiting[self._at - 1]

    def pop(self) -> Node:
        return self._open.pop()

    def setDocumentLocator(self, locator: Locator) -> None: pass

    def startPrefixMapping(self, prefix: str | None, uri: str | None) -> None:
        self._new_spaces.append((prefix, uri or ""))
        scope = self._scopes[-1].copy()
        self._scopes.append(scope)
        scope[uri or ""] = prefix or None

    def endPrefixMapping(self, prefix: str | None) -> None:
        self._scopes.pop()

    def _name_in(self, space: str, name: str) -> str:
        prefix = self._scopes[-1][space]
        return f"{prefix}:{name}" if prefix else name

    def startElementNS(self, name: tuple[str | None, str], tagName: str | None, attrs: AttributesNSImpl) -> None:
        space, local = name
        if space:
            node = self._new_element(space, tagName or self._name_in(space, local))
        else:
            node = self._new_element(None, local)
        for (uri, key), value in attrs.items():
            if uri:
                node.setAttributeNS(uri, self._name_in(uri, key), value)
            else:
                node.setAttribute(key, value)
        for prefix, uri in self._new_spaces:
            node.setAttributeNS(_XMLNS, f"xmlns:{prefix}" if prefix else "xmlns", uri)
        self._new_spaces.clear()
        self._enter(node)

    def startElement(self, name: str, attrs: AttributesImpl) -> None:
        node = self._new_element(None, name)
        for key, value in attrs.items():
            node.setAttribute(key, value)
        self._enter(node)

    def startElement(self, name: str, attrs: dict[str, str]) -> None:
        self.startElement(name, AttributesImpl(attrs))

    def _new_element(self, space: str | None, name: str) -> Element:
        document = self.document
        if document is None:
            return self.buildDocument(space, name)
        return document.createElement(name) if space is None else document.createElementNS(space, name)

    def _enter(self, node: Element) -> None:
        self._waiting.append((START_ELEMENT, node))
        self._open.append(node)

    def endElementNS(self, name: tuple[str | None, str], tagName: str | None) -> None:
        self._waiting.append((END_ELEMENT, self.pop()))

    def endElement(self, name: str) -> None:
        self._waiting.append((END_ELEMENT, self.pop()))

    def comment(self, s: str) -> None:
        document = self.document
        if document is None:
            self._early.append((COMMENT, s, ""))
        else:
            self._waiting.append((COMMENT, document.createComment(s)))

    def processingInstruction(self, target: str, data: str) -> None:
        document = self.document
        if document is None:
            self._early.append((PROCESSING_INSTRUCTION, target, data))
        else:
            self._waiting.append((PROCESSING_INSTRUCTION, document.createProcessingInstruction(target, data)))

    def _new_text(self, kind: str, text: str) -> Text:
        document = self.document
        if document is None:
            raise AttributeError("'NoneType' object has no attribute 'createTextNode'")
        node = document.createTextNode(text)
        self._waiting.append((kind, node))
        return node

    def ignorableWhitespace(self, chars: str) -> None:
        self._new_text(IGNORABLE_WHITESPACE, chars)

    def characters(self, chars: str) -> None:
        self._new_text(CHARACTERS, chars)

    def startDocument(self) -> None:
        if self.documentFactory is None:
            self.documentFactory = _implementation

    def buildDocument(self, uri: str | None, tagname: str) -> Element:
        factory = self.documentFactory
        if factory is None:
            raise AttributeError("'NoneType' object has no attribute 'createDocument'")
        document = factory.createDocument(uri, tagname, None)
        self.document = document
        self._waiting.append((START_DOCUMENT, document))
        self._open.append(document)
        for kind, text, data in self._early:
            if kind == COMMENT:
                self._waiting.append((kind, document.createComment(text)))
            else:
                self._waiting.append((kind, document.createProcessingInstruction(text, data)))
        self._early.clear()
        return document.documentElement

    def endDocument(self) -> None:
        document = self.document
        if document is None:
            raise IndexError("pop from empty list")
        self._waiting.append((END_DOCUMENT, document))
        self.pop()

    def clear(self) -> None:
        self.document = None

class ErrorHandler:
    def warning(self, exception: object) -> None:
        print(exception)

    def error(self, exception: Exception) -> None:
        raise exception

    def fatalError(self, exception: Exception) -> None:
        raise exception

class DOMEventStream:
    def __init__(self, stream: _Source, parser: ExpatParser, bufsize: int) -> None:
        self.stream = stream
        self.parser = parser
        self.bufsize = bufsize
        self.pulldom = PullDOM()
        self.reset()

    def reset(self) -> None:
        self.pulldom = PullDOM()
        self.parser.setFeature(feature_namespaces, 1)
        self.parser.setContentHandler(self.pulldom)

    def __iter__(self) -> Self:
        return self

    def __next__(self) -> tuple[str, Node]:
        event = self.getEvent()
        if event is None:
            raise StopIteration
        return event

    def getEvent(self) -> tuple[str, Node] | None:
        while (event := self.pulldom._next_event()) is None:
            data = self.stream.read(self.bufsize)
            if not data:
                self.parser.close()
                return None
            self.parser.feed(data)
        return event

    def expandNode(self, node: Node) -> None:
        above: list[Node] = [node]
        while (event := self.getEvent()) is not None:
            kind, child = event
            if child is node:
                return
            if kind == END_ELEMENT:
                above.pop()
                continue
            above[-1].appendChild(child)
            if kind == START_ELEMENT:
                above.append(child)

    def clear(self) -> None:
        del self.pulldom
        del self.parser
        del self.stream

# Also puts every node into the document.
class SAX2DOM(PullDOM):
    def startElementNS(self, name: tuple[str | None, str], tagName: str | None, attrs: AttributesNSImpl) -> None:
        super().startElementNS(name, tagName, attrs)
        self._place(self._open[-1], self._open[-2])

    def startElement(self, name: str, attrs: AttributesImpl) -> None:
        super().startElement(name, attrs)
        self._place(self._open[-1], self._open[-2])

    def startElement(self, name: str, attrs: dict[str, str]) -> None:
        self.startElement(name, AttributesImpl(attrs))

    # The first element is in the document already.
    def _place(self, node: Node, above: Node) -> None:
        if node.parentNode is None:
            above.appendChild(node)

    def processingInstruction(self, target: str, data: str) -> None:
        super().processingInstruction(target, data)
        if not self._waiting or not self._open:
            raise TypeError("'NoneType' object is not subscriptable")
        self._open[-1].appendChild(self._waiting[-1][1])

    def ignorableWhitespace(self, chars: str) -> None:
        super().ignorableWhitespace(chars)
        self._open[-1].appendChild(self._waiting[-1][1])

    def characters(self, chars: str) -> None:
        super().characters(chars)
        self._open[-1].appendChild(self._waiting[-1][1])

def parse(
    stream_or_string: StrPath | _Source, parser: ExpatParser | None = None, bufsize: int | None = None,
) -> DOMEventStream:
    size = default_bufsize if bufsize is None else bufsize
    source = open(stream_or_string, "rb") if isinstance(stream_or_string, str) else stream_or_string
    return DOMEventStream(source, ExpatParser() if parser is None else parser, size)

def parseString(string: str, parser: ExpatParser | None = None) -> DOMEventStream:
    return DOMEventStream(StringIO(string), ExpatParser() if parser is None else parser, len(string))
