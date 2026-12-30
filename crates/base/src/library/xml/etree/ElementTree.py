# Later: iterparse(parser)
# XML as a tree of elements: reads it, writes it, and finds things in it.
import os
import sys
from builtins.elements import Element, QName, _COMMENT, _INSTRUCTION, _find, _find_text, _search
from builtins.expat import _Broken, _Reader, _error_text
from collections import deque
from io import open
from typing import Callable, Iterable, Iterator, Literal, Protocol, StrPath, runtime_checkable
from warnings import _warned_here

def RefuseLater(allowed: bool, text: str) -> None: ...

VERSION = "1.3.0"

class _Reads(Protocol):
    def read(self, size: int = -1, /) -> str | bytes: ...

class _WritesBytes(Protocol):
    def write(self, data: bytes, /) -> object: ...

class _WritesText(Protocol):
    def write(self, data: str, /) -> object: ...

class ParseError(SyntaxError):
    def __init__(self, message: str = "") -> None:
        super().__init__(message)
        self.code = 0
        self.position = (0, 0)

def iselement(element: object) -> bool:
    return isinstance(element, Element)

def SubElement(parent: Element, tag: str | QName, /, attrib: dict[str, str] = {}, **extra: str) -> Element:
    element = Element(tag, attrib)
    element.attrib.update(extra)
    parent.append(element)
    return element

def Comment(text: str | None = None) -> Element:
    element = Element(_COMMENT)
    element.text = text
    return element

def ProcessingInstruction(target: str, text: str | None = None) -> Element:
    element = Element(_INSTRUCTION)
    element.text = f"{target} {text}" if text else target
    return element

PI = ProcessingInstruction

class TreeBuilder:
    def __init__(
        self, element_factory: Callable[[str, dict[str, str]], Element] | None = None, *,
        comment_factory: Callable[[str | None], Element] | None = None,
        pi_factory: Callable[[str, str | None], Element] | None = None,
        insert_comments: bool = False, insert_pis: bool = False,
    ) -> None:
        self._makes_element = element_factory
        self._makes_comment = comment_factory
        self._makes_instruction = pi_factory
        self._keeps_comments = insert_comments
        self._keeps_instructions = insert_pis
        self._texts: list[str] = []
        self._open: list[Element] = []
        self._root: Element | None = None
        self._last: Element | None = None
        self._is_after = False

    def close(self) -> Element:
        RefuseLater(self._root is not None, "a tree without an element is not supported yet")
        return Element("") if self._root is None else self._root

    # Text belongs into the last element, or after it if that has ended.
    def _flush(self) -> None:
        last = self._last
        if self._texts and last is not None:
            text = "".join(self._texts)
            self._texts.clear()
            if self._is_after:
                last.tail = (last.tail or "") + text
            else:
                last.text = (last.text or "") + text

    def data(self, data: str, /) -> None:
        if self._last is not None:
            self._texts.append(data)

    def start(self, tag: str, attrs: dict[str, str], /) -> Element:
        self._flush()
        element = Element(tag, attrs) if self._makes_element is None else self._makes_element(tag, attrs)
        if self._open:
            self._open[-1].append(element)
        elif self._root is not None:
            raise ParseError("multiple elements on top level")
        else:
            self._root = element
        self._open.append(element)
        self._last = element
        self._is_after = False
        return element

    def end(self, tag: str, /) -> Element:
        self._flush()
        if not self._open:
            raise IndexError("pop from empty stack")
        element = self._open.pop()
        self._last = element
        self._is_after = True
        return element

    def comment(self, text: str | None, /) -> Element:
        make = self._makes_comment
        return self._add(Comment(text) if make is None else make(text), self._keeps_comments)

    def pi(self, target: str, text: str | None = None, /) -> Element:
        make = self._makes_instruction
        element = ProcessingInstruction(target, text) if make is None else make(target, text)
        return self._add(element, self._keeps_instructions)

    def _add(self, element: Element, is_kept: bool) -> Element:
        self._flush()
        if is_kept and self._open:
            self._open[-1].append(element)
            self._last = element
            self._is_after = True
        return element

def _in_braces(name: str) -> str:
    return "{" + name if "}" in name else name

def _problem_of(reader: _Reader, code: int, text: str = "") -> ParseError:
    line, column, _ = reader._where()
    error = ParseError(f"{text or _error_text(code)}: line {line}, column {column}")
    error.code, error.position = code, (line, column)
    return error

def _fed(reader: _Reader, data: str | bytes | bytearray, is_last: bool) -> None:
    try:
        reader._take(data, is_last)
    except _Broken as error:
        raise _problem_of(reader, error.code) from None

def _flushed(reader: _Reader) -> None:
    defers = reader._defers
    reader._defers = False
    _fed(reader, b"", False)
    reader._defers = defers

class XMLParser(_Reader):
    def __init__(self, *, target: TreeBuilder | None = None, encoding: str | None = None) -> None:
        super().__init__(encoding, "}")
        self.target = target or TreeBuilder()
        self.entity: dict[str, str] = {}
        self.version = "Expat 2.7.4"

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        self.target.start(_in_braces(name), {_in_braces(key): value for key, value in attributes})
        return True

    def _closes(self, name: str) -> bool:
        self.target.end(_in_braces(name))
        return True

    def _text(self, text: str) -> bool:
        self.target.data(text)
        return True

    def _comment(self, text: str) -> bool:
        self.target.comment(text)
        return True

    def _instruction(self, target: str, text: str) -> bool:
        self.target.pi(target, text)
        return True

    def _other(self, text: str) -> None:
        if text[:1] == "&":
            if text[1:-1] not in self.entity:
                raise _problem_of(self, 11, f"undefined entity {text}")
            self.target.data(self.entity[text[1:-1]])

    def feed(self, data: str | bytes | bytearray, /) -> None:
        _fed(self, data, False)

    def flush(self) -> None:
        _flushed(self)

    def close(self) -> Element:
        _fed(self, b"", True)
        return self.target.close()

def XMLParser(*, target: TreeBuilder | None = None, encoding: str | None = None) -> XMLParser:
    return XMLParser(target=target, encoding=encoding)

def XMLParser[R](*, target: _Target[R], encoding: str | None = None) -> _TargetParser[R]:
    return _TargetParser(target, encoding)

_EVENTS = ("start", "end", "start-ns", "end-ns", "comment", "pi")

# Keeps what happens for somebody who asks later.
class _EventParser(XMLParser):
    def __init__(self, _wanted: Iterable[str] | None) -> None:
        super().__init__()
        self._wanted = ["end"] if _wanted is None else list(_wanted)
        self._happened: deque[tuple[str, Element]] = deque()
        for event in self._wanted:
            if event not in _EVENTS:
                raise ValueError(f"unknown event {event!r}")
            RefuseLater(event[-3:] != "-ns", "`start-ns` and `end-ns` among the events are not supported yet")

    def _note(self, event: str, element: Element) -> bool:
        if event in self._wanted:
            self._happened.append((event, element))
        return True

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        attrs = {_in_braces(key): value for key, value in attributes}
        return self._note("start", self.target.start(_in_braces(name), attrs))

    def _closes(self, name: str) -> bool:
        return self._note("end", self.target.end(_in_braces(name)))

    def _comment(self, text: str) -> bool:
        return self._note("comment", self.target.comment(text))

    def _instruction(self, target: str, text: str) -> bool:
        return self._note("pi", self.target.pi(target, text))

class XMLPullParser:
    def __init__(self, events: Iterable[str] | None = None) -> None:
        self._parser: _EventParser | None = _EventParser(events)
        self._happened = self._parser._happened
        self._failure: ParseError | None = None

    def feed(self, data: str | bytes | bytearray) -> None:
        if self._parser is None:
            raise ValueError("feed() called after end of stream")
        if data:
            try:
                self._parser.feed(data)
            except ParseError as error:
                self._failure = error

    def flush(self) -> None:
        if self._parser is None:
            raise ValueError("flush() called after end of stream")
        self._parser.flush()

    def close(self) -> None:
        parser, self._parser = self._parser, None
        if parser is None:
            raise AttributeError("'NoneType' object has no attribute 'close'")
        parser.close()

    def read_events(self) -> Iterator[tuple[str, Element]]:
        while self._happened:
            yield self._happened.popleft()
        if self._failure is not None:
            failure, self._failure = self._failure, None
            raise failure

# What reads a source in pieces, and what closes it.
def _opened(source: StrPath | _Reads) -> tuple[Callable[[int], str | bytes], Callable[[], None]]:
    if isinstance(source, str):
        file = open(source, "rb")
        return file.read, file.close
    return source.read, lambda: None

# Reads a source while somebody asks for what happens in it.
class _Reading:
    def __init__(self, _source: StrPath | _Reads, _parser: XMLParser) -> None:
        self._read, self._close = _opened(_source)
        self._parser = _parser
        self._root: Element | None = None
        self._is_last = False

    @property
    def root(self) -> Element:
        RefuseLater(self._root is not None, "`root` before all events have been read is not supported yet")
        return Element("") if self._root is None else self._root

    def _go_on(self) -> None:
        data = self._read(16384)
        if data:
            self._parser.feed(data)
        else:
            self._is_last = True
            self._root = self._parser.close()
            self._close()

    def close(self) -> None:
        self._is_last = True
        self._close()

class _Events(_Reading):
    def __init__(self, _source: StrPath | _Reads, _events: Iterable[str] | None) -> None:
        parser = _EventParser(_events)
        super().__init__(_source, parser)
        self._happened = parser._happened
        self._failure: ParseError | None = None

    def __iter__(self) -> _Events:
        return self

    # What comes before an error is seen first.
    def __next__(self) -> tuple[str, Element]:
        while not self._happened:
            if self._failure is not None:
                self.close()
                failure, self._failure = self._failure, None
                raise failure
            if self._is_last:
                raise StopIteration
            try:
                self._go_on()
            except ParseError as error:
                self._failure = error
        return self._happened.popleft()

class _SpaceParser(XMLParser):
    def __init__(self) -> None:
        super().__init__()
        self._happened: deque[tuple[str, tuple[str, str]]] = deque()

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        self._happened.append(("start-ns", (prefix or "", uri or "")))

class _SpaceEvents(_Reading):
    def __init__(self, _source: StrPath | _Reads) -> None:
        parser = _SpaceParser()
        super().__init__(_source, parser)
        self._happened = parser._happened

    def __iter__(self) -> _SpaceEvents:
        return self

    def __next__(self) -> tuple[str, tuple[str, str]]:
        while not self._happened:
            if self._is_last:
                raise StopIteration
            self._go_on()
        return self._happened.popleft()

def iterparse(source: StrPath | _Reads, events: Iterable[Literal["start-ns"]]) -> _SpaceEvents:
    return _SpaceEvents(source)

def iterparse(source: StrPath | _Reads, events: Iterable[str] | None = None) -> _Events:
    return _Events(source, events)

def fromstring(text: str | bytes | bytearray, parser: XMLParser | None = None) -> Element:
    parser = parser or XMLParser()
    parser.feed(text)
    return parser.close()

XML = fromstring

def fromstringlist(sequence: Iterable[str | bytes], parser: XMLParser | None = None) -> Element:
    parser = parser or XMLParser()
    for text in sequence:
        parser.feed(text)
    return parser.close()

def XMLID(text: str | bytes, parser: XMLParser | None = None) -> tuple[Element, dict[str, Element]]:
    root = fromstring(text, parser)
    return root, {element.attrib["id"]: element for element in root.iter() if element.attrib.get("id")}

def parse(source: StrPath | _Reads, parser: XMLParser | None = None) -> ElementTree:
    tree = ElementTree()
    tree.parse(source, parser)
    return tree

class ElementTree:
    def __init__(
        self, element: Element | None = None, file: StrPath | _Reads | None = None,
    ) -> None:
        self._root = element
        if file is not None:
            self.parse(file)

    def getroot(self) -> Element:
        RefuseLater(self._root is not None, "`getroot` of a tree without an element is not supported yet")
        return Element("") if self._root is None else self._root

    def _top(self, name: str) -> Element:
        if self._root is None:
            raise AttributeError(f"'NoneType' object has no attribute '{name}'")
        return self._root

    def _setroot(self, element: Element) -> None:
        self._root = element

    def parse(self, source: StrPath | _Reads, parser: XMLParser | None = None) -> Element:
        read, close = _opened(source)
        parser = parser or XMLParser()
        try:
            while data := read(65536):
                parser.feed(data)
            root = parser.close()
        finally:
            close()
        self._root = root
        return root

    def iter(self, tag: str | QName | None = None) -> Iterator[Element]:
        return self._top("iter").iter(tag)

    def find(
        self, path: str, namespaces: dict[str, str] | None = None, *, _place: str = __place__,
    ) -> Element | None:
        for found in _search(self._top("find"), _from_top(path, _place), namespaces):
            return found
        return None

    def findall(
        self, path: str, namespaces: dict[str, str] | None = None, *, _place: str = __place__,
    ) -> list[Element]:
        return list(_search(self._top("findall"), _from_top(path, _place), namespaces))

    def iterfind(
        self, path: str, namespaces: dict[str, str] | None = None, *, _place: str = __place__,
    ) -> Iterator[Element]:
        return _find(self._top("iterfind"), _from_top(path, _place), namespaces)

    def findtext(self, path: str, *, _place: str = __place__) -> str | None:
        return _find_text(self._top("findtext"), _from_top(path, _place), None, None)

    def findtext(
        self, path: str, default: str, namespaces: dict[str, str] | None = None, *, _place: str = __place__,
    ) -> str:
        return _find_text(self._top("findtext"), _from_top(path, _place), default, namespaces) or ""

    def findtext(
        self, path: str, default: str | None = None, namespaces: dict[str, str] | None = None, *,
        _place: str = __place__,
    ) -> str | None:
        return _find_text(self._top("findtext"), _from_top(path, _place), default, namespaces)

    def write(
        self, file_or_filename: StrPath, encoding: str | None = None, xml_declaration: bool | None = None,
        default_namespace: str | None = None, method: str | None = None, *, short_empty_elements: bool = True,
    ) -> None:
        encoding = encoding or "us-ascii"
        pieces = self._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)
        is_text = encoding.lower() == "unicode"
        text = "".join(pieces).replace("\n", os.linesep)
        data = text.encode("utf-8" if is_text else encoding, "xmlcharrefreplace")
        with open(file_or_filename, "wb") as file:
            file.write(data)

    def write(
        self, file_or_filename: _WritesText, encoding: Literal["unicode"], xml_declaration: bool | None = None,
        default_namespace: str | None = None, method: str | None = None, *, short_empty_elements: bool = True,
    ) -> None:
        for piece in self._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements):
            file_or_filename.write(piece)

    def write(
        self, file_or_filename: _WritesBytes, encoding: str | None = None, xml_declaration: bool | None = None,
        default_namespace: str | None = None, method: str | None = None, *, short_empty_elements: bool = True,
    ) -> None:
        encoding = encoding or "us-ascii"
        pieces = self._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)
        for data in _encoded(pieces, encoding):
            file_or_filename.write(data)

    def _pieces(
        self, encoding: str, declares: bool | None, default: str | None, method: str | None, is_short: bool,
    ) -> list[str]:
        method = method or "xml"
        if method not in ("xml", "html", "text"):
            raise ValueError(f"unknown method {method!r}")
        writer = _Writer(method == "html", is_short)
        name = encoding.lower()
        if method == "xml" and (declares or declares is None and name not in ("unicode", "utf-8", "us-ascii")):
            shown = "utf-8" if name == "unicode" else encoding
            writer._pieces.append(f"<?xml version='1.0' encoding='{shown}'?>\n")
        if self._root is None:
            raise TypeError("ElementTree not initialized")
        if method == "text":
            return [*writer._pieces, *self._root.itertext(), *([self._root.tail] if self._root.tail else [])]
        writer._name(self._root, default)
        writer._write(self._root)
        return writer._pieces

def _from_top(path: str, place: str) -> str:
    if path[:1] == "/":
        path = "." + path
        _warned_here(FutureWarning(
            "This search is broken in 1.3 and earlier, and will be fixed in a future version.  "
            f"If you rely on the current behaviour, change it to {path!r}"
        ), place)
    return path

# The bytes of texts, in pieces of about 8 KiB.
def _encoded(texts: list[str], encoding: str) -> Iterator[bytes]:
    kept: list[bytes] = []
    size = 0
    for text in texts:
        data = text.encode(encoding, "xmlcharrefreplace")
        if encoding.lower() in ("utf-16", "utf16"):
            encoding = "utf-16-le"
        elif encoding.lower() in ("utf-32", "utf32"):
            encoding = "utf-32-le"
        if len(data) >= 8192 and kept:
            yield b"".join(kept)
            kept.clear()
            size = 0
        kept.append(data)
        size += len(data)
        if size >= 8192:
            yield b"".join(kept)
            kept.clear()
            size = 0
    if kept:
        yield b"".join(kept)

_namespace_map: dict[str, str] = {
    "http://www.w3.org/XML/1998/namespace": "xml",
    "http://www.w3.org/1999/xhtml": "html",
    "http://www.w3.org/1999/02/22-rdf-syntax-ns#": "rdf",
    "http://schemas.xmlsoap.org/wsdl/": "wsdl",
    "http://www.w3.org/2001/XMLSchema": "xs",
    "http://www.w3.org/2001/XMLSchema-instance": "xsi",
    "http://purl.org/dc/elements/1.1/": "dc",
}

def register_namespace(prefix: str, uri: str) -> None:
    if prefix[:2] == "ns" and prefix[2:].isdecimal():
        raise ValueError("Prefix format reserved for internal use")
    for known in [known for known in _namespace_map if known == uri or _namespace_map[known] == prefix]:
        del _namespace_map[known]
    _namespace_map[uri] = prefix

_EMPTY_TAGS = {
    "area", "base", "basefont", "br", "col", "embed", "frame", "hr", "img", "input", "isindex", "link", "meta",
    "param", "source", "track", "wbr",
}

class _Writer:
    def __init__(self, _is_html: bool, _is_short: bool) -> None:
        self._is_html = _is_html
        self._is_short = _is_short
        self._pieces: list[str] = []
        # How each name is written, and the prefix of each namespace.
        self._names: dict[str, str] = {}
        self._prefixes: dict[str, str] = {}

    def _name(self, root: Element, default: str | None) -> None:
        if default:
            self._prefixes[default] = ""
        for element in root.iter():
            if element._tag[:1] != "\0":
                self._add(element._tag, default)
                for key in element.attrib:
                    self._add(key, default)

    def _add(self, name: str, default: str | None) -> None:
        if name in self._names:
            return
        if name[:1] != "{":
            if default:
                raise ValueError("cannot use non-qualified names with default_namespace option")
            self._names[name] = name
            return
        uri, is_whole, tag = name[1:].rpartition("}")
        if not is_whole:
            raise ValueError("not enough values to unpack (expected 2, got 1)")
        if uri not in self._prefixes:
            prefix = _namespace_map.get(uri) or f"ns{len(self._prefixes)}"
            if prefix == "xml":
                self._names[name] = f"xml:{tag}"
                return
            self._prefixes[uri] = prefix
        prefix = self._prefixes[uri]
        self._names[name] = f"{prefix}:{tag}" if prefix else tag

    def _write(self, root: Element) -> None:
        add = self._pieces.append
        self._start(root, True)
        # The elements that are open, and how many of their children are written.
        elements, places = [root], [0]
        while elements:
            element, place = elements[-1], places[-1]
            if place < len(element._children):
                places[-1] += 1
                child = element._children[place]
                self._start(child, False)
                elements.append(child)
                places.append(0)
                continue
            elements.pop()
            places.pop()
            if element._tag[:1] != "\0" and self._has_end(element):
                add(f"</{self._names[element._tag]}>")
            if element.tail:
                add(_escaped(element.tail))

    def _has_end(self, element: Element) -> bool:
        if self._is_html:
            return element._tag.lower() not in _EMPTY_TAGS
        return bool(element.text or element._children) or not self._is_short

    def _start(self, element: Element, is_root: bool) -> None:
        add = self._pieces.append
        text = element.text or ""
        if element._tag[:1] == "\0":
            RefuseLater(not element._children, "elements within a comment or an instruction are not supported yet")
            add(f"<!--{element.text}-->" if element._tag == _COMMENT else f"<?{element.text}?>")
            return
        add("<" + self._names[element._tag])
        if is_root:
            for prefix, uri in sorted((prefix, uri) for uri, prefix in self._prefixes.items()):
                value = _escaped_for_html(uri) if self._is_html else _escaped_attribute(uri)
                add(f' xmlns:{prefix}="{value}"' if prefix else f' xmlns="{value}"')
        for key, value in element.attrib.items():
            value = _escaped_for_html(value) if self._is_html else _escaped_attribute(value)
            add(f' {self._names[key]}="{value}"')
        if not self._is_html and not self._has_end(element):
            add(" />")
            return
        add(">")
        if text:
            add(text if self._is_html and element._tag.lower() in ("script", "style") else _escaped(text))

def _escaped(text: str) -> str:
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")

def _escaped_attribute(text: str) -> str:
    text = _escaped(text).replace('"', "&quot;").replace("\r", "&#13;")
    return text.replace("\n", "&#10;").replace("\t", "&#09;")

def _escaped_for_html(text: str) -> str:
    return text.replace("&", "&amp;").replace(">", "&gt;").replace('"', "&quot;")

def tostring(
    element: Element, encoding: Literal["unicode"], method: str | None = None, *,
    xml_declaration: bool | None = None, default_namespace: str | None = None, short_empty_elements: bool = True,
) -> str:
    return "".join(
        ElementTree(element)._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)
    )

def tostring(
    element: Element, encoding: str | None = None, method: str | None = None, *,
    xml_declaration: bool | None = None, default_namespace: str | None = None, short_empty_elements: bool = True,
) -> bytes:
    encoding = encoding or "us-ascii"
    pieces = ElementTree(element)._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)
    return "".join(pieces).encode(encoding, "xmlcharrefreplace")

def tostringlist(
    element: Element, encoding: Literal["unicode"], method: str | None = None, *,
    xml_declaration: bool | None = None, default_namespace: str | None = None, short_empty_elements: bool = True,
) -> list[str]:
    return ElementTree(element)._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)

def tostringlist(
    element: Element, encoding: str | None = None, method: str | None = None, *,
    xml_declaration: bool | None = None, default_namespace: str | None = None, short_empty_elements: bool = True,
) -> list[bytes]:
    encoding = encoding or "us-ascii"
    pieces = ElementTree(element)._pieces(encoding, xml_declaration, default_namespace, method, short_empty_elements)
    return list(_encoded(pieces, encoding))

def dump(elem: Element | ElementTree) -> None:
    tree = ElementTree(elem) if isinstance(elem, Element) else elem
    pieces = tree._pieces("unicode", None, None, None, True)
    tail = tree.getroot().tail
    sys.stdout.write("".join(pieces) + ("" if tail and tail[-1] == "\n" else "\n"))

def indent(tree: Element | ElementTree, space: str = "  ", level: int = 0) -> None:
    root = tree if isinstance(tree, Element) else tree.getroot()
    if level < 0:
        raise ValueError(f"Initial indentation level must be >= 0, got {level}")
    if root._children:
        _indent(root, "\n" + level * space, space)

def _indent(element: Element, before: str, space: str) -> None:
    inner = before + space
    if not element.text or not element.text.strip():
        element.text = inner
    for child in element._children:
        if child._children:
            _indent(child, inner, space)
        if not child.tail or not child.tail.strip():
            child.tail = inner
    last = element._children[-1]
    if not last.tail or not last.tail.strip():
        last.tail = before

@runtime_checkable
class _TakesStart(Protocol):
    def start(self, tag: str, attrs: dict[str, str], /) -> object: ...

@runtime_checkable
class _TakesEnd(Protocol):
    def end(self, tag: str, /) -> object: ...

@runtime_checkable
class _TakesData(Protocol):
    def data(self, data: str, /) -> object: ...

@runtime_checkable
class _TakesComment(Protocol):
    def comment(self, text: str, /) -> object: ...

@runtime_checkable
class _TakesInstruction(Protocol):
    def pi(self, target: str, data: str, /) -> object: ...

@runtime_checkable
class _TakesDoctype(Protocol):
    def doctype(self, name: str, pubid: str | None, system: str | None, /) -> object: ...

@runtime_checkable
class _TakesSpace(Protocol):
    def start_ns(self, prefix: str, uri: str, /) -> object: ...

@runtime_checkable
class _TakesSpaceEnd(Protocol):
    def end_ns(self, prefix: str, /) -> object: ...

class _Target[R](Protocol):
    def close(self) -> R: ...

class _Closes(Protocol):
    def close(self) -> object: ...

# With this one, there is always a class that has what `isinstance` asks for.
class _TakesAll:
    def start(self, tag: str, attrs: dict[str, str], /) -> None: pass
    def end(self, tag: str, /) -> None: pass
    def data(self, data: str, /) -> None: pass
    def comment(self, text: str, /) -> None: pass
    def pi(self, target: str, data: str, /) -> None: pass
    def doctype(self, name: str, pubid: str | None, system: str | None, /) -> None: pass
    def start_ns(self, prefix: str, uri: str, /) -> None: pass
    def end_ns(self, prefix: str, /) -> None: pass
    def close(self) -> None: pass

# Hands the parts of a document to an object that has methods for some of them.
class _TargetParser[R](_Reader):
    def __init__(self, target: _Target[R], encoding: str | None = None) -> None:
        super().__init__(encoding, "}")
        self.target = target
        self._taker: _Closes | _TakesAll = target
        self.entity: dict[str, str] = {}
        self.version = "Expat 2.7.4"

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesStart):
            taker.start(_in_braces(name), {_in_braces(key): value for key, value in attributes})
        return True

    def _closes(self, name: str) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesEnd):
            taker.end(_in_braces(name))
        return True

    def _text(self, text: str) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesData):
            taker.data(text)
        return True

    def _comment(self, text: str) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesComment):
            taker.comment(text)
        return True

    def _instruction(self, target: str, text: str) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesInstruction):
            taker.pi(target, text)
        return True

    def _starts_doctype(self, name: str, system: str | None, public: str | None, has_more: bool) -> bool:
        taker = self._taker
        if isinstance(taker, _TakesDoctype):
            taker.doctype(name, public, system)
        return True

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        taker = self._taker
        if isinstance(taker, _TakesSpace):
            taker.start_ns(prefix or "", uri or "")

    def _ends_space(self, prefix: str | None) -> None:
        taker = self._taker
        if isinstance(taker, _TakesSpaceEnd):
            taker.end_ns(prefix or "")

    def _other(self, text: str) -> None:
        if text[:1] == "&":
            if text[1:-1] not in self.entity:
                raise _problem_of(self, 11, f"undefined entity {text}")
            self._text(self.entity[text[1:-1]])

    def feed(self, data: str | bytes | bytearray, /) -> None:
        _fed(self, data, False)

    def flush(self) -> None:
        _flushed(self)

    def close(self) -> R:
        _fed(self, b"", True)
        return self.target.close()

# Writes a document in the one form that all documents with the same meaning have.
class C14NWriterTarget:
    def __init__(
        self, write: Callable[[str], object], *, with_comments: bool = False, strip_text: bool = False,
        rewrite_prefixes: bool = False, qname_aware_tags: Iterable[str] | None = None,
        qname_aware_attrs: Iterable[str] | None = None, exclude_attrs: Iterable[str] | None = None,
        exclude_tags: Iterable[str] | None = None,
    ) -> None:
        self._write = write
        self._shows_comments = with_comments
        self._strips = strip_text
        self._renames = rewrite_prefixes
        self._named_tags = set(qname_aware_tags or [])
        self._named_attributes = set(qname_aware_attrs or [])
        self._hidden_attributes = set(exclude_attrs or [])
        self._hidden_tags = set(exclude_tags or [])
        self._texts: list[str] = []
        # The namespaces that each open element declares in the document, and in what is written.
        self._known: list[list[tuple[str, str]]] = [[]]
        if not rewrite_prefixes:
            self._known.insert(0, list(_namespace_map.items()))
        self._written: list[list[tuple[str, str]]] = [[("http://www.w3.org/XML/1998/namespace", "xml")]]
        self._prefixes: dict[str, str] = {}
        self._keeps_spaces = [False]
        # An element that waits for its text, since that can be a name, and its namespaces.
        self._waiting: tuple[str, dict[str, str], list[tuple[str, str]]] | None = None
        self._place = "before"
        self._hidden = 0

    # A name as it is written here.
    def _shown(self, name: str) -> tuple[str, str]:
        uri, _, tag = name[1:].rpartition("}") if name[:1] == "{" else ("", "", name)
        seen: set[str] = set()
        for spaces in reversed(self._written):
            for known, prefix in spaces:
                if known == uri and prefix not in seen:
                    return f"{prefix}:{tag}" if prefix else tag, uri
                seen.add(prefix)
        if self._renames:
            prefix = self._prefixes.setdefault(uri, f"n{len(self._prefixes)}")
            self._written[-1].append((uri, prefix))
            return f"{prefix}:{tag}", uri
        if not uri and "" not in seen:
            return tag, uri
        for spaces in reversed(self._known):
            for known, prefix in spaces:
                if known == uri:
                    self._written[-1].append((uri, prefix))
                    return f"{prefix}:{tag}" if prefix else tag, uri
        if not uri:
            return tag, uri
        raise ValueError(f'Namespace "{uri}" is not declared in scope')

    # The name that a text like `prefix:tag` stands for.
    def _meant(self, text: str) -> str:
        prefix, _, tag = text.partition(":")
        for spaces in reversed(self._known):
            for uri, known in spaces:
                if known == prefix:
                    return f"{{{uri}}}{tag}"
        raise ValueError(f'Prefix {prefix} of QName "{text}" is not declared in scope')

    def data(self, data: str) -> None:
        if not self._hidden:
            self._texts.append(data)

    def _flush(self) -> None:
        text = "".join(self._texts)
        self._texts.clear()
        if self._strips and not self._keeps_spaces[-1]:
            text = text.strip()
        if self._waiting is not None:
            tag, attrs, own = self._waiting
            self._waiting = None
            is_name = _looks_like_name(text)
            self._open(tag, attrs, own, text if is_name else "")
            if is_name:
                return
        if text and self._place == "within":
            self._write(_escaped_for_all(text))

    def start_ns(self, prefix: str, uri: str) -> None:
        if not self._hidden:
            if self._texts:
                self._flush()
            self._known[-1].append((uri, prefix or ""))

    def start(self, tag: str, attrs: dict[str, str]) -> None:
        if self._hidden or tag in self._hidden_tags:
            self._hidden += 1
            return
        if self._texts:
            self._flush()
        own: list[tuple[str, str]] = []
        self._written.append(own)
        if tag in self._named_tags:
            self._waiting = (tag, attrs, own)
        else:
            self._open(tag, attrs, own, "")

    def _open(self, tag: str, attrs: dict[str, str], own: list[tuple[str, str]], text: str) -> None:
        attrs = {key: value for key, value in attrs.items() if key not in self._hidden_attributes}
        meant: dict[str, str] = {text: self._meant(text)} if text else {}
        for key in self._named_attributes:
            if _looks_like_name(attrs.get(key, "")):
                meant[attrs[key]] = self._meant(attrs[key])
        names = {tag, *attrs, *meant.values()}
        shown = {name: self._shown(name) for name in sorted(names, key=_uri_first)}
        spaces = [(f"xmlns:{prefix}" if prefix else "xmlns", uri) for uri, prefix in own]
        self._write("<" + shown[tag][0])
        for name, uri in sorted(spaces):
            self._write(f' {name}="{_escaped_value(uri)}"')
        for key, value in sorted(attrs.items()):
            if key in self._named_attributes and value in meant:
                value = shown[meant[value]][0]
            name = shown[key][0] if shown[key][1] else key
            self._write(f' {name}="{_escaped_value(value)}"')
        self._write(">")
        if text:
            self._write(_escaped_for_all(shown[meant[text]][0]))
        space = attrs.get("{http://www.w3.org/XML/1998/namespace}space")
        self._keeps_spaces.append(space == "preserve" if space else self._keeps_spaces[-1])
        self._place = "within"
        self._known.append([])

    def end(self, tag: str) -> None:
        if self._hidden:
            self._hidden -= 1
            return
        if self._texts:
            self._flush()
        self._write(f"</{self._shown(tag)[0]}>")
        self._keeps_spaces.pop()
        self._place = "after" if len(self._keeps_spaces) == 1 else "within"
        self._written.pop()
        self._known.pop()

    def comment(self, text: str) -> None:
        if self._shows_comments and not self._hidden:
            self._aside(f"<!--{_escaped_for_all(text)}-->")

    def pi(self, target: str, data: str) -> None:
        if not self._hidden:
            self._aside(f"<?{target} {_escaped_for_all(data)}?>" if data else f"<?{target}?>")

    def _aside(self, text: str) -> None:
        if self._place == "after":
            self._write("\n")
        elif self._place == "within" and self._texts:
            self._flush()
        self._write(text)
        if self._place == "before":
            self._write("\n")

def _uri_first(name: str) -> list[str]:
    return name.split("}", 1)

def _looks_like_name(text: str) -> bool:
    prefix, colon, name = text.removesuffix("\n").partition(":")
    return colon != "" and _is_word(prefix) and _is_word(name)

def _is_word(text: str) -> bool:
    return text != "" and all(letter == "_" or letter.isalnum() for letter in text)

def _escaped_for_all(text: str) -> str:
    return _escaped(text).replace("\r", "&#xD;")

def _escaped_value(text: str) -> str:
    text = text.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")
    return text.replace("\t", "&#x9;").replace("\n", "&#xA;").replace("\r", "&#xD;")

class _CanonicalTarget(C14NWriterTarget):
    def close(self) -> None:
        pass

# Reads one of the sources, and hands it to what writes the canonical form.
def _canonical(target: _CanonicalTarget, data: str | bytes | None, source: StrPath | _Reads | None) -> None:
    parser = _TargetParser(target)
    if data is not None:
        parser.feed(data)
    elif source is not None:
        read, close = _opened(source)
        try:
            while more := read(65536):
                parser.feed(more)
        finally:
            close()
    parser.close()

def canonicalize(
    xml_data: str | bytes | None = None, *, from_file: StrPath | _Reads | None = None, with_comments: bool = False,
    strip_text: bool = False, rewrite_prefixes: bool = False, qname_aware_tags: Iterable[str] | None = None,
    qname_aware_attrs: Iterable[str] | None = None, exclude_attrs: Iterable[str] | None = None,
    exclude_tags: Iterable[str] | None = None,
) -> str:
    if xml_data is None and from_file is None:
        raise ValueError("Either 'xml_data' or 'from_file' must be provided as input")
    pieces: list[str] = []
    _canonical(_CanonicalTarget(
        pieces.append, with_comments=with_comments, strip_text=strip_text, rewrite_prefixes=rewrite_prefixes,
        qname_aware_tags=qname_aware_tags, qname_aware_attrs=qname_aware_attrs, exclude_attrs=exclude_attrs,
        exclude_tags=exclude_tags,
    ), xml_data, from_file)
    return "".join(pieces)

def canonicalize(
    xml_data: str | bytes | None = None, *, out: _WritesText, from_file: StrPath | _Reads | None = None,
    with_comments: bool = False, strip_text: bool = False, rewrite_prefixes: bool = False,
    qname_aware_tags: Iterable[str] | None = None, qname_aware_attrs: Iterable[str] | None = None,
    exclude_attrs: Iterable[str] | None = None, exclude_tags: Iterable[str] | None = None,
) -> None:
    if xml_data is None and from_file is None:
        raise ValueError("Either 'xml_data' or 'from_file' must be provided as input")
    _canonical(_CanonicalTarget(
        out.write, with_comments=with_comments, strip_text=strip_text, rewrite_prefixes=rewrite_prefixes,
        qname_aware_tags=qname_aware_tags, qname_aware_attrs=qname_aware_attrs, exclude_attrs=exclude_attrs,
        exclude_tags=exclude_tags,
    ), xml_data, from_file)
