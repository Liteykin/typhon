# Later: StringTypes defproperty
# Documents as trees that programs can read and change.
from builtins.dom import Attr, CDATASection, CharacterData, Childless, Comment, DOMImplementation
from builtins.dom import DOMImplementationLS, Document, DocumentFragment, DocumentLS, DocumentType, Element, ElementInfo
from builtins.dom import EmptyNodeList, Entity, Identified, NamedNodeMap, Node, NodeList, Notation, Options
from builtins.dom import ProcessingInstruction, ReadOnlySequentialNamedNodeMap, Text, TypeInfo
from builtins.dom import _features_in, _has_all, _implementation, _parse_file, _parse_text, _Reads
from typing import Literal, StrPath
from xml.sax.expatreader import ExpatParser

def RefuseLater(allowed: bool, text: str) -> None: ...

EMPTY_NAMESPACE: str | None = None
EMPTY_PREFIX: str | None = None
XMLNS_NAMESPACE = "http://www.w3.org/2000/xmlns/"

AttributeList = NamedNodeMap

def parse(file: StrPath | _Reads, parser: ExpatParser | None = None, bufsize: int | None = None) -> Document:
    RefuseLater(parser is None and not bufsize, "a document that a parser of the program reads")
    return _parse_file(file, Options())

def parseString(string: str | bytes, parser: ExpatParser | None = None) -> Document:
    RefuseLater(parser is None, "a document that a parser of the program reads")
    return _parse_text(string, Options())

def getDOMImplementation(features: Literal[None] = None) -> DOMImplementation:
    return _implementation

def getDOMImplementation(features: str | list[tuple[str, str | None]] | None) -> DOMImplementation | None:
    wanted = _features_in(features) if isinstance(features, str) else features or []
    return _implementation if _has_all(_implementation, wanted) else None
