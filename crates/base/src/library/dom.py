# XML documents as trees of nodes, for `xml.dom` and the modules in it.
import os
from builtins.based import _list
from builtins.dom_names import Node as _NodeKinds
from builtins.dom_names import HierarchyRequestErr, IndexSizeErr, InuseAttributeErr, InvalidCharacterErr
from builtins.dom_names import NamespaceErr, NoModificationAllowedErr, NotFoundErr, NotSupportedErr
from builtins.dom_names import WrongDocumentErr
from builtins.expat import _Broken, _Entity, _Reader
from builtins.functions import _dict_keys, _dict_values
from io import BytesIO, StringIO, open
from pyexpat import _expat_error
from typing import Callable, Literal, Protocol, Self, StrPath
from xml.utils import is_valid_name

def RefuseLater(allowed: bool, text: str) -> None: ...

_XML = "http://www.w3.org/XML/1998/namespace"
_XMLNS = "http://www.w3.org/2000/xmlns/"

class _Reads(Protocol):
    def read(self, size: int = -1, /) -> str | bytes: ...

class _Writes(Protocol):
    def write(self, text: str, /) -> object: ...

class NodeFilter:
    __module__ = "xml.dom.NodeFilter"
    FILTER_ACCEPT = 1
    FILTER_REJECT = 2
    FILTER_SKIP = 3
    SHOW_ALL = 0xFFFFFFFF
    SHOW_ELEMENT = 0x1
    SHOW_ATTRIBUTE = 0x2
    SHOW_TEXT = 0x4
    SHOW_CDATA_SECTION = 0x8
    SHOW_ENTITY_REFERENCE = 0x10
    SHOW_ENTITY = 0x20
    SHOW_PROCESSING_INSTRUCTION = 0x40
    SHOW_COMMENT = 0x80
    SHOW_DOCUMENT = 0x100
    SHOW_DOCUMENT_TYPE = 0x200
    SHOW_DOCUMENT_FRAGMENT = 0x400
    SHOW_NOTATION = 0x800

    def acceptNode(self, node: Node) -> int:
        raise NotImplementedError

class NodeList[T](_list[T]):
    __module__ = "xml.dom.minicompat"

    def item(self, index: int) -> T | None:
        return self[index] if 0 <= index < len(self) else None

    @property
    def length(self) -> int:
        return len(self)

    @length.setter
    def length(self, value: int) -> None:
        raise NoModificationAllowedErr("attempt to modify read-only attribute 'length'")

# What a node has that can't have any children. In Python, this is a tuple.
class EmptyNodeList[T](NodeList[T]):
    __module__ = "xml.dom.minicompat"

class TypeInfo:
    __module__ = "xml.dom.minidom"

    def __init__(self, namespace: str | None, name: str | None) -> None:
        self.namespace = namespace
        self.name = name

    def __repr__(self) -> str:
        if self.namespace:
            return f"<TypeInfo {self.name!r} (from {self.namespace!r})>"
        return f"<TypeInfo {self.name!r}>"

_no_type = TypeInfo(None, None)

# What a document says about the elements with one name.
class ElementInfo:
    __module__ = "xml.dom.minidom"

    def __init__(self, tagName: str) -> None:
        self.tagName = tagName
        self._types: dict[str, str] = {}
        self._is_empty = False
        self._has_only_elements = False

    def getAttributeType(self, aname: str) -> TypeInfo:
        kind = self._types.get(aname)
        if kind is None:
            return _no_type
        if kind[0] == "(":
            return TypeInfo(None, "enumeration")
        if kind.startswith("NOTATION"):
            raise KeyError(kind)
        return TypeInfo(None, kind.lower())

    def getAttributeTypeNS(self, namespaceURI: str | None, localName: str) -> TypeInfo:
        return _no_type

    def isElementContent(self) -> bool:
        return self._has_only_elements

    def isEmpty(self) -> bool:
        return self._is_empty

    def isId(self, aname: str) -> bool:
        return self._types.get(aname) == "ID"

    def isIdNS(self, namespaceURI: str | None, localName: str) -> bool:
        return False

class _HandlesData(Protocol):
    def handle(self, operation: int, key: str, data: object, src: Node, dst: Node | None, /) -> object: ...

def _lacks(node: Node, name: str) -> AttributeError:
    return AttributeError(f"'{type(node).__name__}' object has no attribute '{name}'")

# What only some nodes have raises an error for the others, so that nobody has to ask for the class.
class Node(_NodeKinds):
    __module__ = "xml.dom.minidom"
    nodeType = 0
    # The kinds of nodes that can be in this one.
    _takes: tuple[int, ...] = ()

    def __init__(self) -> None:
        self.parentNode: Node | None = None
        self.ownerDocument: Document | None = None
        self.nextSibling: Node | None = None
        self.previousSibling: Node | None = None
        self.namespaceURI: str | None = None
        self._nodes: NodeList[Node] | None = None
        self._data_of_user: dict[str, tuple[object, _HandlesData | None]] | None = None

    def __bool__(self) -> bool:
        return True

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *error: object) -> None:
        self.unlink()

    # Its class, its place in memory and what else its text says in errors.
    def _shown(self) -> str:
        kind = type(self)
        return f"<{kind.__module__}.{kind.__qualname__} object at {hex(id(self))}>"

    @property
    def nodeName(self) -> str:
        raise _lacks(self, "nodeName")

    @property
    def nodeValue(self) -> str | None:
        return None

    @nodeValue.setter
    def nodeValue(self, value: str) -> None:
        RefuseLater(False, "a value for a node that can't have one")

    @property
    def localName(self) -> str | None:
        return None

    @property
    def prefix(self) -> str | None:
        return None

    @property
    def childNodes(self) -> NodeList[Node]:
        kept = self._nodes
        if kept is None:
            kept = self._nodes = NodeList[Node]()
        return kept

    @property
    def firstChild(self) -> Node | None:
        kept = self._nodes
        return kept[0] if kept else None

    @property
    def lastChild(self) -> Node | None:
        kept = self._nodes
        return kept[-1] if kept else None

    @property
    def attributes(self) -> NamedNodeMap | None:
        return None

    @property
    def tagName(self) -> str:
        raise _lacks(self, "tagName")

    @property
    def data(self) -> str:
        raise _lacks(self, "data")

    @data.setter
    def data(self, value: str) -> None:
        RefuseLater(False, "`data` of a node that can't have any")

    @property
    def target(self) -> str:
        raise _lacks(self, "target")

    @property
    def wholeText(self) -> str:
        raise _lacks(self, "wholeText")

    def getAttribute(self, attname: str) -> str:
        raise _lacks(self, "getAttribute")

    def getAttributeNS(self, namespaceURI: str | None, localName: str) -> str:
        raise _lacks(self, "getAttributeNS")

    def getAttributeNode(self, attrname: str) -> Attr | None:
        raise _lacks(self, "getAttributeNode")

    def hasAttribute(self, name: str) -> bool:
        raise _lacks(self, "hasAttribute")

    def hasAttributes(self) -> bool:
        raise _lacks(self, "hasAttributes")

    def setAttribute(self, attname: str, value: str) -> None:
        raise _lacks(self, "setAttribute")

    def removeAttribute(self, name: str) -> None:
        raise _lacks(self, "removeAttribute")

    def getElementsByTagName(self, name: str) -> NodeList[Element]:
        raise _lacks(self, "getElementsByTagName")

    def getElementsByTagNameNS(self, namespaceURI: str, localName: str) -> NodeList[Element]:
        raise _lacks(self, "getElementsByTagNameNS")

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        raise _lacks(self, "writexml")

    # A document also says which encoding it has.
    def _write_all(
        self, writer: _Writes, addindent: str, newl: str, encoding: str | None, standalone: bool | None,
    ) -> None:
        self.writexml(writer, "", addindent, newl)

    def _text_of(self, indent: str, newl: str, encoding: str | None, standalone: bool | None) -> str:
        out = StringIO()
        self._write_all(out, indent, newl, encoding, standalone)
        return out.getvalue()

    def toxml(self, encoding: Literal[None] = None, standalone: bool | None = None) -> str:
        return self._text_of("", "", None, standalone)

    def toxml(self, encoding: str, standalone: bool | None = None) -> bytes:
        "".encode(encoding)
        return self._text_of("", "", encoding, standalone).encode(encoding, "xmlcharrefreplace")

    def toprettyxml(
        self, indent: str = "\t", newl: str = "\n", encoding: Literal[None] = None, standalone: bool | None = None,
    ) -> str:
        return self._text_of(indent, newl, None, standalone)

    def toprettyxml(
        self, indent: str = "\t", newl: str = "\n", *, encoding: str, standalone: bool | None = None,
    ) -> bytes:
        "".encode(encoding)
        return self._text_of(indent, newl, encoding, standalone).encode(encoding, "xmlcharrefreplace")

    def toprettyxml(self, indent: str, newl: str, encoding: str, standalone: bool | None = None) -> bytes:
        return self.toprettyxml(indent, newl, encoding=encoding, standalone=standalone)

    def hasChildNodes(self) -> bool:
        return bool(self._nodes)

    def isSameNode(self, other: Node) -> bool:
        return self is other

    def isSupported(self, feature: str, version: str | None) -> bool:
        document = self.ownerDocument
        if document is None:
            raise AttributeError("'NoneType' object has no attribute 'implementation'")
        return document.implementation.hasFeature(feature, version)

    def getInterface(self, feature: str) -> Node | None:
        return self if self.isSupported(feature, None) else None

    def getUserData(self, key: str) -> object:
        kept = self._data_of_user
        return None if kept is None or key not in kept else kept[key][0]

    def setUserData(self, key: str, data: object, handler: _HandlesData | None) -> object:
        old = self.getUserData(key)
        kept = self._data_of_user
        if kept is None:
            kept = self._data_of_user = {}
        if data is None:
            kept.pop(key, None)
        else:
            kept[key] = (data, handler)
        return old

    def _tell(self, operation: int, other: Node | None) -> None:
        kept = self._data_of_user
        if kept is not None:
            for key, (data, handler) in list(kept.items()):
                if handler is not None:
                    handler.handle(operation, key, data, self, other)

    def appendChild[N: Node](self, node: N) -> N:
        self._add(node, None)
        return node

    def insertBefore[N: Node](self, newChild: N, refChild: Node | None) -> N:
        if isinstance(self, Childless):
            raise HierarchyRequestErr(f"{self.nodeName} nodes do not have children")
        if isinstance(self, Entity):
            raise HierarchyRequestErr("cannot insert children below an entity node")
        self._add(newChild, refChild)
        return newChild

    def replaceChild[N: Node](self, newChild: Node, oldChild: N) -> N | None:
        return oldChild if self._replace(newChild, oldChild) else None

    def removeChild[N: Node](self, oldChild: N) -> N:
        self._remove(oldChild)
        return oldChild

    def _check_child(self, node: Node) -> None:
        if node.nodeType not in self._takes:
            raise HierarchyRequestErr(f"{node._shown()} cannot be child of {self._shown()}")
        above: Node | None = self if node._nodes else None
        while above is not None:
            RefuseLater(above is not node, "a node within itself")
            above = above.parentNode

    # Puts a node before another one, or at the end.
    def _add(self, node: Node, before: Node | None) -> None:
        if node.nodeType == 11:
            for child in list(node.childNodes):
                self._add(child, before)
            return
        self._check_child(node)
        parent = node.parentNode
        if parent is not None:
            parent._remove(node)
        if before is None:
            self._link(node)
            return
        nodes = self.childNodes
        at = _place_of(nodes, before)
        nodes.insert(at, node)
        node.nextSibling = before
        before.previousSibling = node
        node.previousSibling = nodes[at - 1] if at else None
        if at:
            nodes[at - 1].nextSibling = node
        node.parentNode = self

    def _link(self, node: Node) -> None:
        nodes = self.childNodes
        last = nodes[-1] if nodes else None
        if last is not None:
            last.nextSibling = node
        node.previousSibling = last
        node.nextSibling = None
        nodes.append(node)
        node.parentNode = self

    def _replace(self, new: Node, old: Node) -> bool:
        if new.nodeType == 11:
            after = old.nextSibling
            self._remove(old)
            self._add(new, after)
            return True
        self._check_child(new)
        if new is old:
            return False
        parent = new.parentNode
        if parent is not None:
            parent._remove(new)
        nodes = self.childNodes
        nodes[_place_of(nodes, old)] = new
        before, after = old.previousSibling, old.nextSibling
        new.parentNode, old.parentNode = self, None
        new.previousSibling, new.nextSibling = before, after
        old.previousSibling = old.nextSibling = None
        if before is not None:
            before.nextSibling = new
        if after is not None:
            after.previousSibling = new
        return True

    def _remove(self, node: Node) -> None:
        nodes = self.childNodes
        del nodes[_place_of(nodes, node)]
        before, after = node.previousSibling, node.nextSibling
        if after is not None:
            after.previousSibling = before
        if before is not None:
            before.nextSibling = after
        node.nextSibling = node.previousSibling = node.parentNode = None

    # Joins texts that follow each other, and leaves out empty ones.
    def normalize(self) -> None:
        kept: list[Node] = []
        for child in list(self.childNodes):
            last = kept[-1] if kept else None
            if child.nodeType != 3:
                kept.append(child)
                if child.nodeType == 1:
                    child.normalize()
                continue
            if child.data and (last is None or last.nodeType != 3):
                kept.append(child)
                continue
            if child.data and last is not None:
                last.data += child.data
            after = child.nextSibling
            if last is not None:
                last.nextSibling = after
            if after is not None:
                after.previousSibling = last
            child.unlink()
        nodes = self.childNodes
        nodes.clear()
        nodes.extend(kept)

    def cloneNode(self, deep: bool | int) -> Node | None:
        document = self.ownerDocument
        if document is None:
            raise AttributeError("'NoneType' object has no attribute 'createElementNS'")
        return document._copy(self, bool(deep))

    def unlink(self) -> None:
        self.parentNode = None
        self.ownerDocument = None
        nodes = self._nodes
        if nodes:
            for child in nodes:
                child.unlink()
            self._nodes = None
        self.previousSibling = None
        self.nextSibling = None

def _place_of(nodes: NodeList[Node], node: Node) -> int:
    for at, other in enumerate(nodes):
        if other is node:
            return at
    raise NotFoundErr()

class DocumentFragment(Node):
    __module__ = "xml.dom.minidom"
    nodeType = 11
    _takes = (1, 3, 4, 5, 7, 8, 12)

    @property
    def nodeName(self) -> str:
        return "#document-fragment"

class Attr(Node):
    __module__ = "xml.dom.minidom"
    nodeType = 2
    _takes = (3, 5)

    def __init__(
        self, qName: str, namespaceURI: str | None = None, localName: str | None = None, prefix: str | None = None,
    ) -> None:
        super().__init__()
        self.ownerElement: Element | None = None
        self.specified = False
        self.namespaceURI = namespaceURI
        self._name = qName
        self._local = localName
        self._prefix = prefix
        self._text: str | None = None
        self._is_id = False

    @property
    def childNodes(self) -> NodeList[Node]:
        kept = self._nodes
        if kept is None:
            text = Text()
            text._data = self._text or ""
            kept = self._nodes = NodeList[Node]([text])
        return kept

    @property
    def firstChild(self) -> Node | None:
        nodes = self.childNodes
        return nodes[0] if nodes else None

    @property
    def lastChild(self) -> Node | None:
        nodes = self.childNodes
        return nodes[-1] if nodes else None

    def hasChildNodes(self) -> bool:
        return bool(self.childNodes)

    @property
    def localName(self) -> str:
        return self._local or self._name.split(":", 1)[-1]

    @property
    def nodeName(self) -> str:
        return self._name

    @property
    def name(self) -> str:
        return self._name

    @name.setter
    def name(self, value: str) -> None:
        self._name = value

    @property
    def value(self) -> str:
        text = self._text
        if text is None:
            raise AttributeError("'xml.dom.minidom.Attr' object has no attribute '_value'")
        return text

    @value.setter
    def value(self, value: str) -> None:
        self._text = value
        nodes = self._nodes
        if nodes is not None:
            nodes[0].data = value

    @property
    def nodeValue(self) -> str:
        return self.value

    @nodeValue.setter
    def nodeValue(self, value: str) -> None:
        self.value = value

    @property
    def prefix(self) -> str | None:
        return self._prefix

    @prefix.setter
    def prefix(self, prefix: str | None) -> None:
        if prefix == "xmlns" and self.namespaceURI and self.namespaceURI != _XMLNS:
            raise NamespaceErr("illegal use of 'xmlns' prefix for the wrong namespace")
        self._prefix = prefix
        self._name = self.localName if prefix is None else f"{prefix}:{self.localName}"

    @property
    def isId(self) -> bool:
        info = self._info()
        return self._is_id or info is not None and not self.namespaceURI and info.isId(self._name)

    @property
    def schemaType(self) -> TypeInfo:
        info = self._info()
        return _no_type if info is None or self.namespaceURI else info.getAttributeType(self._name)

    def _info(self) -> ElementInfo | None:
        document, element = self.ownerDocument, self.ownerElement
        return None if document is None or element is None else document._get_elem_info(element)

    def unlink(self) -> None:
        element = self.ownerElement
        if element is not None:
            element._drop(self)
        self._is_id = False
        self.childNodes.clear()

type _Key = tuple[str | None, str]

# The attributes of an element. What changes here also changes there.
class NamedNodeMap:
    __module__ = "xml.dom.minidom"

    def __init__(self, attrs: dict[str, Attr], attrsNS: dict[_Key, Attr], ownerElement: Element | None) -> None:
        self._attrs = attrs
        self._named = attrsNS
        self._owner = ownerElement

    @property
    def length(self) -> int:
        return len(self._attrs)

    def item(self, index: int) -> Attr | None:
        try:
            return self._attrs[list(self._attrs)[index]]
        except IndexError:
            return None

    def items(self) -> list[tuple[str, str]]:
        return [(attribute._name, attribute.value) for attribute in self._attrs.values()]

    def itemsNS(self) -> list[tuple[_Key, str]]:
        return [((node.namespaceURI, node.localName), node.value) for node in self._attrs.values()]

    def __contains__(self, key: str) -> bool:
        return key in self._attrs

    def __contains__(self, key: _Key) -> bool:
        return key in self._named

    def keys(self) -> _dict_keys[str, Attr]:
        return self._attrs.keys()

    def keysNS(self) -> _dict_keys[_Key, Attr]:
        return self._named.keys()

    def values(self) -> _dict_values[str, Attr]:
        return self._attrs.values()

    def get(self, name: str) -> Attr | None:
        return self._attrs.get(name)

    def get(self, name: str, value: Attr | None) -> Attr | None:
        return self._attrs.get(name, value)

    def __len__(self) -> int:
        return len(self._attrs)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, NamedNodeMap) and self._attrs is other._attrs

    def __getitem__(self, name: str) -> Attr:
        return self._attrs[name]

    def __getitem__(self, name: _Key) -> Attr:
        return self._named[name]

    def __setitem__(self, name: str, value: str) -> None:
        node = self._attrs.get(name)
        if node is None:
            node = Attr(name)
            if self._owner is not None:
                node.ownerDocument = self._owner.ownerDocument
            self.setNamedItem(node)
        node.value = value

    def __setitem__(self, name: str, value: Attr) -> None:
        self.setNamedItem(value)

    def __delitem__(self, name: str) -> None:
        self._attrs[name].unlink()

    def __delitem__(self, name: _Key) -> None:
        self._named[name].unlink()

    def getNamedItem(self, name: str) -> Attr | None:
        return self._attrs.get(name)

    def getNamedItemNS(self, namespaceURI: str | None, localName: str) -> Attr | None:
        return self._named.get((namespaceURI, localName))

    def _removed(self, node: Attr | None) -> Attr:
        if node is None:
            raise NotFoundErr()
        del self._attrs[node._name]
        del self._named[node.namespaceURI, node.localName]
        node.ownerElement = None
        return node

    def removeNamedItem(self, name: str) -> Attr:
        return self._removed(self.getNamedItem(name))

    def removeNamedItemNS(self, namespaceURI: str | None, localName: str) -> Attr:
        return self._removed(self.getNamedItemNS(namespaceURI, localName))

    def setNamedItem(self, node: Node) -> Attr | None:
        if not isinstance(node, Attr):
            raise HierarchyRequestErr(f"{node._shown()} cannot be child of {_shown_map(self)}")
        old = self._attrs.get(node._name)
        if old is not None:
            old.unlink()
        self._attrs[node._name] = node
        self._named[node.namespaceURI, node.localName] = node
        node.ownerElement = self._owner
        return old

    def setNamedItemNS(self, node: Node) -> Attr | None:
        return self.setNamedItem(node)


def _shown_map(nodes: NamedNodeMap) -> str:
    return f"<xml.dom.minidom.NamedNodeMap object at {hex(id(nodes))}>"

class ReadOnlySequentialNamedNodeMap[N: Node]:
    __module__ = "xml.dom.minidom"

    def __init__(self, seq: list[N] | None = None) -> None:
        self._all: list[N] = [] if seq is None else seq

    def __len__(self) -> int:
        return len(self._all)

    @property
    def length(self) -> int:
        return len(self._all)

    @length.setter
    def length(self, value: int) -> None:
        raise NoModificationAllowedErr("attempt to modify read-only attribute 'length'")

    def getNamedItem(self, name: str) -> N | None:
        for node in self._all:
            if node.nodeName == name:
                return node
        return None

    def getNamedItemNS(self, namespaceURI: str | None, localName: str) -> N | None:
        for node in self._all:
            if node.namespaceURI == namespaceURI and node.localName == localName:
                return node
        return None

    def __getitem__(self, name: str) -> N:
        node = self.getNamedItem(name)
        if node is None:
            raise KeyError(name)
        return node

    def __getitem__(self, name: _Key) -> N:
        node = self.getNamedItemNS(name[0], name[1])
        if node is None:
            raise KeyError(name)
        return node

    def item(self, index: int) -> N | None:
        return self._all[index] if 0 <= index < len(self._all) else None

    def removeNamedItem(self, name: str) -> None:
        raise NoModificationAllowedErr("NamedNodeMap instance is read-only")

    def removeNamedItemNS(self, namespaceURI: str | None, localName: str) -> None:
        raise NoModificationAllowedErr("NamedNodeMap instance is read-only")

    def setNamedItem(self, node: Node | None) -> None:
        raise NoModificationAllowedErr("NamedNodeMap instance is read-only")

    def setNamedItemNS(self, node: Node | None) -> None:
        raise NoModificationAllowedErr("NamedNodeMap instance is read-only")

def _escaped(text: str) -> str:
    if "&" in text or "<" in text or ">" in text:
        return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    return text

def _escaped_value(text: str) -> str:
    text = _escaped(text)
    for letter, name in ('"', "&quot;"), ("\r", "&#13;"), ("\n", "&#10;"), ("\t", "&#9;"):
        if letter in text:
            text = text.replace(letter, name)
    return text

class Element(Node):
    __module__ = "xml.dom.minidom"
    nodeType = 1
    _takes = (1, 7, 8, 3, 4, 5)

    def __init__(
        self, tagName: str, namespaceURI: str | None = None, prefix: str | None = None, localName: str | None = None,
    ) -> None:
        super().__init__()
        self._tag = tagName
        self.namespaceURI = namespaceURI
        self._prefix = prefix
        self._local = localName
        self._attrs: dict[str, Attr] | None = None
        self._named: dict[_Key, Attr] = {}

    def _shown(self) -> str:
        return f"<DOM Element: {self._tag} at {hex(id(self))}>"

    @property
    def tagName(self) -> str:
        return self._tag

    @property
    def schemaType(self) -> TypeInfo:
        return _no_type

    @property
    def nodeName(self) -> str:
        return self._tag

    @property
    def localName(self) -> str:
        return self._local or self._tag.split(":", 1)[-1]

    @property
    def prefix(self) -> str | None:
        return self._prefix

    def _all(self) -> dict[str, Attr]:
        kept = self._attrs
        if kept is None:
            kept = self._attrs = {}
        return kept

    @property
    def attributes(self) -> NamedNodeMap:
        return NamedNodeMap(self._all(), self._named, self)

    def hasAttributes(self) -> bool:
        return bool(self._attrs)

    def getAttributeNode(self, attrname: str) -> Attr | None:
        kept = self._attrs
        return None if kept is None else kept.get(attrname)

    def getAttributeNodeNS(self, namespaceURI: str | None, localName: str) -> Attr | None:
        return self._named.get((namespaceURI, localName))

    def getAttribute(self, attname: str) -> str:
        node = self.getAttributeNode(attname)
        return "" if node is None else node.value

    def getAttributeNS(self, namespaceURI: str | None, localName: str) -> str:
        node = self.getAttributeNodeNS(namespaceURI, localName)
        return "" if node is None else node.value

    def hasAttribute(self, name: str) -> bool:
        return self.getAttributeNode(name) is not None

    def hasAttributeNS(self, namespaceURI: str | None, localName: str) -> bool:
        return self.getAttributeNodeNS(namespaceURI, localName) is not None

    def _put(self, node: Attr) -> None:
        self._all()[node._name] = node
        self._named[node.namespaceURI, node.localName] = node
        node.ownerElement = self

    def _drop(self, node: Attr) -> None:
        kept = self._all()
        del kept[node._name]
        del self._named[node.namespaceURI, node.localName]

    def setAttribute(self, attname: str, value: str) -> None:
        node = self.getAttributeNode(attname)
        if node is None:
            node = Attr(attname)
            node.value = value
            node.ownerDocument = self.ownerDocument
            self.setAttributeNode(node)
        elif node._text != value:
            node.value = value

    def setAttributeNS(self, namespaceURI: str | None, qualifiedName: str, value: str) -> None:
        prefix, name = _parts_of_name(qualifiedName)
        node = self.getAttributeNodeNS(namespaceURI, name)
        if node is None:
            node = Attr(qualifiedName, namespaceURI, name, prefix)
            node.value = value
            node.ownerDocument = self.ownerDocument
            self.setAttributeNode(node)
        else:
            if node._text != value:
                node.value = value
            if node._prefix != prefix:
                node._prefix = prefix
                node._name = qualifiedName

    def setAttributeNode(self, attr: Attr) -> Attr | None:
        if attr.ownerElement is not None and attr.ownerElement is not self:
            raise InuseAttributeErr("attribute node already owned")
        same_name = self.getAttributeNode(attr._name)
        if same_name is not None:
            self.removeAttributeNode(same_name)
        same_key = self.getAttributeNodeNS(attr.namespaceURI, attr.localName)
        if same_key is not None and same_key is not same_name:
            self.removeAttributeNode(same_key)
        self._put(attr)
        if same_name is not attr:
            return same_name
        return None if same_key is attr else same_key

    def setAttributeNodeNS(self, attr: Attr) -> Attr | None:
        return self.setAttributeNode(attr)

    def removeAttribute(self, name: str) -> None:
        self.removeAttributeNode(self.getAttributeNode(name))

    def removeAttributeNS(self, namespaceURI: str | None, localName: str) -> None:
        self.removeAttributeNode(self.getAttributeNodeNS(namespaceURI, localName))

    def removeAttributeNode(self, node: Attr | None) -> Attr:
        if node is None or not self.hasAttribute(node._name):
            raise NotFoundErr()
        node.unlink()
        node.ownerDocument = self.ownerDocument
        return node

    def removeAttributeNodeNS(self, node: Attr | None) -> Attr:
        return self.removeAttributeNode(node)

    def setIdAttribute(self, name: str) -> None:
        self.setIdAttributeNode(self.getAttributeNode(name))

    def setIdAttributeNS(self, namespaceURI: str | None, localName: str) -> None:
        self.setIdAttributeNode(self.getAttributeNodeNS(namespaceURI, localName))

    def setIdAttributeNode(self, idAttr: Attr | None) -> None:
        if idAttr is None or idAttr.ownerElement is not self:
            raise NotFoundErr()
        idAttr._is_id = True

    def getElementsByTagName(self, name: str) -> NodeList[Element]:
        return _with_tag(self, name, NodeList[Element]())

    def getElementsByTagNameNS(self, namespaceURI: str, localName: str) -> NodeList[Element]:
        return _with_key(self, namespaceURI, localName, NodeList[Element]())

    def cloneNode(self, deep: bool | int) -> Element:
        document = self.ownerDocument
        if document is None:
            raise AttributeError("'NoneType' object has no attribute 'createElementNS'")
        return document._copy_element(self, bool(deep))

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        writer.write(f"{indent}<{self._tag}")
        attributes = self._attrs
        if attributes is not None:
            for name, node in attributes.items():
                writer.write(f' {name}="')
                writer.write(_escaped_value(node.value))
                writer.write('"')
        nodes = self._nodes
        if not nodes:
            writer.write(f"/>{newl}")
            return
        writer.write(">")
        if len(nodes) == 1 and nodes[0].nodeType in (3, 4):
            nodes[0].writexml(writer, "", "", "")
        else:
            writer.write(newl)
            for node in nodes:
                node.writexml(writer, indent + addindent, addindent, newl)
            writer.write(indent)
        writer.write(f"</{self._tag}>{newl}")

    def unlink(self) -> None:
        attributes = self._attrs
        if attributes is not None:
            for node in list(attributes.values()):
                node.unlink()
        self._attrs = None
        super().unlink()

def _parts_of_name(name: str) -> tuple[str | None, str]:
    prefix, colon, rest = name.partition(":")
    return (prefix, rest) if colon else (None, name)

def _with_tag(node: Node, name: str, found: NodeList[Element]) -> NodeList[Element]:
    for child in node.childNodes:
        if isinstance(child, Element):
            if name == "*" or child._tag == name:
                found.append(child)
            _with_tag(child, name, found)
    return found

def _with_key(node: Node, space: str, name: str, found: NodeList[Element]) -> NodeList[Element]:
    for child in node.childNodes:
        if isinstance(child, Element):
            if (name == "*" or child.localName == name) and (space == "*" or child.namespaceURI == space):
                found.append(child)
            _with_key(child, space, name, found)
    return found

class Childless(Node):
    __module__ = "xml.dom.minidom"

    @property
    def childNodes(self) -> NodeList[Node]:
        return EmptyNodeList[Node]()

    def _add(self, node: Node, before: Node | None) -> None:
        raise HierarchyRequestErr(f"{self.nodeName} nodes cannot have children")

    def _remove(self, node: Node) -> None:
        raise NotFoundErr(f"{self.nodeName} nodes do not have children")

    def _replace(self, new: Node, old: Node) -> bool:
        raise HierarchyRequestErr(f"{self.nodeName} nodes do not have children")

    def normalize(self) -> None: pass

class ProcessingInstruction(Childless):
    __module__ = "xml.dom.minidom"
    nodeType = 7

    def __init__(self, target: str, data: str) -> None:
        super().__init__()
        self._target = target
        self._data = data

    @property
    def target(self) -> str:
        return self._target

    @target.setter
    def target(self, value: str) -> None:
        self._target = value

    @property
    def data(self) -> str:
        return self._data

    @data.setter
    def data(self, value: str) -> None:
        self._data = value

    @property
    def nodeName(self) -> str:
        return self._target

    @nodeName.setter
    def nodeName(self, value: str) -> None:
        self._target = value

    @property
    def nodeValue(self) -> str:
        return self._data

    @nodeValue.setter
    def nodeValue(self, value: str) -> None:
        self._data = value

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        if not is_valid_name(self._target):
            raise InvalidCharacterErr(f"{self._target!r} is not a valid XML name")
        if "?>" in self._data:
            raise ValueError("'?>' is not allowed in a processing instruction node")
        writer.write(f"{indent}<?{self._target} {self._data}?>{newl}")

class CharacterData(Childless):
    __module__ = "xml.dom.minidom"

    def __init__(self) -> None:
        super().__init__()
        self._data = ""

    def _shown(self) -> str:
        return repr(self)

    def __repr__(self) -> str:
        dots = "..." if len(self._data) > 10 else ""
        return f"<DOM {type(self).__name__} node \"{self._data[:10]!r}{dots}\">"

    @property
    def data(self) -> str:
        return self._data

    @data.setter
    def data(self, value: str) -> None:
        self._data = value

    @property
    def nodeValue(self) -> str:
        return self._data

    @nodeValue.setter
    def nodeValue(self, value: str) -> None:
        self._data = value

    @property
    def length(self) -> int:
        return len(self._data)

    def __len__(self) -> int:
        return len(self._data)

    def _check(self, offset: int, count: int) -> None:
        if offset < 0:
            raise IndexSizeErr("offset cannot be negative")
        if offset >= len(self._data):
            raise IndexSizeErr("offset cannot be beyond end of data")
        if count < 0:
            raise IndexSizeErr("count cannot be negative")

    def substringData(self, offset: int, count: int) -> str:
        self._check(offset, count)
        return self._data[offset:offset + count]

    def appendData(self, arg: str) -> None:
        self._data += arg

    def insertData(self, offset: int, arg: str) -> None:
        self._check(offset, 0)
        self._data = self._data[:offset] + arg + self._data[offset:]

    def deleteData(self, offset: int, count: int) -> None:
        self._check(offset, count)
        self._data = self._data[:offset] + self._data[offset + count:]

    def replaceData(self, offset: int, count: int, arg: str) -> None:
        self._check(offset, count)
        self._data = self._data[:offset] + arg + self._data[offset + count:]

class Text(CharacterData):
    __module__ = "xml.dom.minidom"
    nodeType = 3

    @property
    def nodeName(self) -> str:
        return "#text"

    def _like(self) -> Text:
        return Text()

    def splitText(self, offset: int) -> Text:
        if not 0 <= offset <= len(self._data):
            raise IndexSizeErr("illegal offset value")
        rest = self._like()
        rest._data = self._data[offset:]
        rest.ownerDocument = self.ownerDocument
        parent = self.parentNode
        if parent is not None:
            parent._add(rest, self.nextSibling)
        self._data = self._data[:offset]
        return rest

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        text = f"{indent}{self._data}{newl}"
        if text:
            writer.write(_escaped(text))

    # The texts around this one, from the first to the last.
    def _around(self) -> list[Node]:
        first: Node = self
        while (before := first.previousSibling) is not None and before.nodeType in (3, 4):
            first = before
        found = [first]
        while (after := found[-1].nextSibling) is not None and after.nodeType in (3, 4):
            found.append(after)
        return found

    @property
    def wholeText(self) -> str:
        return "".join([node.data for node in self._around()])

    def replaceWholeText(self, content: str) -> Text | None:
        parent = self.parentNode
        for node in self._around():
            if parent is not None and (node is not self or not content):
                parent._remove(node)
        if not content:
            return None
        self._data = content
        return self

    @property
    def isWhitespaceInElementContent(self) -> bool:
        document, parent = self.ownerDocument, self.parentNode
        if self._data.strip() or document is None or not isinstance(parent, Element):
            return False
        info = document._get_elem_info(parent)
        return info is not None and info._has_only_elements

class Comment(CharacterData):
    __module__ = "xml.dom.minidom"
    nodeType = 8

    def __init__(self, data: str) -> None:
        super().__init__()
        self._data = data

    @property
    def nodeName(self) -> str:
        return "#comment"

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        if "--" in self._data:
            raise ValueError("'--' is not allowed in a comment node")
        writer.write(f"{indent}<!--{self._data}-->{newl}")

class CDATASection(Text):
    __module__ = "xml.dom.minidom"
    nodeType = 4

    @property
    def nodeName(self) -> str:
        return "#cdata-section"

    def _like(self) -> Text:
        return CDATASection()

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        if "]]>" in self._data:
            raise ValueError("']]>' not allowed in a CDATA section")
        writer.write(f"<![CDATA[{self._data}]]>")

class Identified:
    __module__ = "xml.dom.minidom"

    def __init__(self, publicId: str | None, systemId: str | None) -> None:
        self.publicId = publicId
        self.systemId = systemId

class DocumentType(Childless, Identified):
    __module__ = "xml.dom.minidom"
    nodeType = 10

    def __init__(self, qualifiedName: str | None) -> None:
        Childless.__init__(self)
        Identified.__init__(self, None, None)
        self.name = _parts_of_name(qualifiedName)[1] if qualifiedName else qualifiedName
        self.internalSubset: str | None = None
        self.entities = ReadOnlySequentialNamedNodeMap[Entity]()
        self.notations = ReadOnlySequentialNamedNodeMap[Notation]()

    @property
    def nodeName(self) -> str:
        return self.name or ""

    def cloneNode(self, deep: bool | int) -> DocumentType | None:
        if self.ownerDocument is not None:
            return None
        other = DocumentType(None)
        other.name = self.name
        if deep:
            other.publicId, other.systemId = self.publicId, self.systemId
            for notation in self.notations._all:
                other.notations._all.append(Notation(notation.nodeName, notation.publicId, notation.systemId))
            for entity in self.entities._all:
                copied = Entity(entity.nodeName, entity.publicId, entity.systemId, entity.notationName)
                other.entities._all.append(copied)
        self._tell(1, other)
        return other

    def writexml(self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "") -> None:
        writer.write("<!DOCTYPE ")
        writer.write(self.name or "None")
        public, system = self.publicId, self.systemId
        if public:
            if not all(_is_public(letter) for letter in public):
                raise ValueError(f"invalid public identifier: {public!r}")
            if not system:
                raise ValueError("a public identifier requires a system identifier")
            writer.write(f"{newl}  PUBLIC {_quoted(public)}{newl}  {_quoted(system)}")
        elif system:
            writer.write(f"{newl}  SYSTEM {_quoted(system)}")
        if self.internalSubset is not None:
            writer.write(" [")
            writer.write(self.internalSubset)
            writer.write("]")
        writer.write(f">{newl}")

def _is_public(letter: str) -> bool:
    return letter.isascii() and letter.isalnum() or letter in "-'()+,./:=?;!*#@$_% \r\n"

def _quoted(text: str) -> str:
    if "'" not in text:
        return f"'{text}'"
    if '"' in text:
        raise ValueError(f"a literal cannot contain both quotes: {text!r}")
    return f'"{text}"'

class Entity(Node, Identified):
    __module__ = "xml.dom.minidom"
    nodeType = 6

    def __init__(self, name: str, publicId: str | None, systemId: str | None, notation: str | None) -> None:
        Node.__init__(self)
        Identified.__init__(self, publicId, systemId)
        self._name = name
        self.notationName = notation
        self.actualEncoding: str | None = None
        self.encoding: str | None = None
        self.version: str | None = None

    @property
    def nodeName(self) -> str:
        return self._name

    def _add(self, node: Node, before: Node | None) -> None:
        raise HierarchyRequestErr("cannot append children to an entity node")

    def _remove(self, node: Node) -> None:
        raise HierarchyRequestErr("cannot remove children from an entity node")

    def _replace(self, new: Node, old: Node) -> bool:
        raise HierarchyRequestErr("cannot replace children of an entity node")

class Notation(Childless, Identified):
    __module__ = "xml.dom.minidom"
    nodeType = 12

    def __init__(self, name: str, publicId: str | None, systemId: str | None) -> None:
        Childless.__init__(self)
        Identified.__init__(self, publicId, systemId)
        self._name = name

    @property
    def nodeName(self) -> str:
        return self._name

class DOMImplementationLS:
    __module__ = "xml.dom.xmlbuilder"
    MODE_SYNCHRONOUS = 1
    MODE_ASYNCHRONOUS = 2

    def createDOMBuilder(self, mode: int, schemaType: str | None) -> DOMBuilder:
        if schemaType is not None:
            raise NotSupportedErr("schemaType not yet supported")
        if mode == 1:
            return DOMBuilder()
        if mode == 2:
            raise NotSupportedErr("asynchronous builders are not supported")
        raise ValueError("unknown value for mode")

    def createDOMWriter(self) -> None:
        raise NotImplementedError("the writer interface hasn't been written yet!")

    def createDOMInputSource(self) -> DOMInputSource:
        return DOMInputSource()

class DOMImplementation(DOMImplementationLS):
    __module__ = "xml.dom.minidom"

    def hasFeature(self, feature: str, version: str | None) -> bool:
        versions = {"core": ("1.0", "2.0"), "xml": ("1.0", "2.0"), "ls-load": ("3.0",)}.get(feature.lower())
        return versions is not None and (not version or version in versions)

    def createDocument(
        self, namespaceURI: str | None, qualifiedName: str | None, doctype: DocumentType | None,
    ) -> Document:
        if doctype is not None and doctype.parentNode is not None:
            raise WrongDocumentErr("doctype object owned by another DOM tree")
        document = Document()
        document.implementation = self
        document.doctype = doctype
        if namespaceURI is None and qualifiedName is None and doctype is None:
            return document
        if not qualifiedName:
            raise InvalidCharacterErr("Element with no name")
        prefix = _parts_of_name(qualifiedName)[0]
        if prefix == "xml" and namespaceURI != _XML:
            raise NamespaceErr("illegal use of 'xml' prefix")
        if prefix and not namespaceURI:
            raise NamespaceErr("illegal use of prefix without namespaces")
        element = document.createElementNS(namespaceURI, qualifiedName)
        if doctype is not None:
            document._add(doctype, None)
            doctype.ownerDocument = document
        document._add(element, None)
        return document

    def createDocumentType(
        self, qualifiedName: str | None, publicId: str | None, systemId: str | None,
    ) -> DocumentType:
        doctype = DocumentType(qualifiedName)
        doctype.publicId = publicId
        doctype.systemId = systemId
        return doctype

    def getInterface(self, feature: str) -> DOMImplementation | None:
        return self if self.hasFeature(feature, None) else None

_implementation = DOMImplementation()

class DocumentLS:
    __module__ = "xml.dom.xmlbuilder"

    @property
    def async_(self) -> bool:
        return False

    @async_.setter
    def async_(self, flag: bool) -> None:
        if flag:
            raise NotSupportedErr("asynchronous document loading is not supported")

    def abort(self) -> None:
        raise NotImplementedError("haven't figured out what this means yet")

    def load(self, uri: str) -> None:
        raise NotImplementedError("haven't written this yet")

    def loadXML(self, source: str) -> None:
        raise NotImplementedError("haven't written this yet")

class Document(Node, DocumentLS):
    __module__ = "xml.dom.minidom"
    nodeType = 9
    _takes = (1, 7, 8, 10)

    def __init__(self) -> None:
        super().__init__()
        self.implementation = _implementation
        self.doctype: DocumentType | None = None
        self.version: str | None = None
        self.encoding: str | None = None
        self.standalone: bool | None = None
        self.actualEncoding: str | None = None
        self.documentURI: str | None = None
        self.strictErrorChecking = False
        self._infos: dict[str, ElementInfo] = {}

    @property
    def nodeName(self) -> str:
        return "#document"

    def isSupported(self, feature: str, version: str | None) -> bool:
        return self.implementation.hasFeature(feature, version)

    def _root(self) -> Element | None:
        for node in self.childNodes:
            if isinstance(node, Element):
                return node
        return None

    @property
    def documentElement(self) -> Element:
        root = self._root()
        RefuseLater(root is not None, "the element of a document that has none")
        assert root is not None
        return root

    def _get_elem_info(self, element: Element) -> ElementInfo | None:
        # Declarations don't know the namespaces of names.
        return None if element.namespaceURI else self._infos.get(element._tag)

    def _add(self, node: Node, before: Node | None) -> None:
        self._check_child(node)
        if before is None:
            parent = node.parentNode
            if parent is not None:
                parent._remove(node)
            if node.nodeType == 1 and self._root() is not None:
                raise HierarchyRequestErr("two document elements disallowed")
        super()._add(node, before)

    # Its neighbours still know the node, as in Python.
    def _remove(self, node: Node) -> None:
        nodes = self.childNodes
        del nodes[_place_of(nodes, node)]
        node.nextSibling = node.previousSibling = node.parentNode = None

    def unlink(self) -> None:
        doctype = self.doctype
        if doctype is not None:
            doctype.unlink()
            self.doctype = None
        super().unlink()

    def createDocumentFragment(self) -> DocumentFragment:
        node = DocumentFragment()
        node.ownerDocument = self
        return node

    def createElement(self, tagName: str) -> Element:
        node = Element(tagName)
        node.ownerDocument = self
        return node

    def createElementNS(self, namespaceURI: str | None, qualifiedName: str) -> Element:
        node = Element(qualifiedName, namespaceURI, _parts_of_name(qualifiedName)[0])
        node.ownerDocument = self
        return node

    def createTextNode(self, data: str) -> Text:
        node = Text()
        node._data = data
        node.ownerDocument = self
        return node

    def createCDATASection(self, data: str) -> CDATASection:
        node = CDATASection()
        node._data = data
        node.ownerDocument = self
        return node

    def createComment(self, data: str) -> Comment:
        node = Comment(data)
        node.ownerDocument = self
        return node

    def createProcessingInstruction(self, target: str, data: str) -> ProcessingInstruction:
        node = ProcessingInstruction(target, data)
        node.ownerDocument = self
        return node

    def createAttribute(self, qName: str) -> Attr:
        node = Attr(qName)
        node._text = ""
        node.ownerDocument = self
        return node

    def createAttributeNS(self, namespaceURI: str | None, qualifiedName: str) -> Attr:
        prefix, name = _parts_of_name(qualifiedName)
        node = Attr(qualifiedName, namespaceURI, name, prefix)
        node._text = ""
        node.ownerDocument = self
        return node

    def getElementsByTagName(self, name: str) -> NodeList[Element]:
        return _with_tag(self, name, NodeList[Element]())

    def getElementsByTagNameNS(self, namespaceURI: str, localName: str) -> NodeList[Element]:
        return _with_key(self, namespaceURI, localName, NodeList[Element]())

    # The last children come first, which only matters if two elements have the same one.
    def getElementById(self, id: str) -> Element | None:
        root = self._root()
        waiting = [] if root is None else [root]
        while waiting:
            element = waiting.pop()
            attributes = element._attrs
            if attributes:
                for node in attributes.values():
                    if node._text == id and node.isId:
                        return element
            waiting.extend([child for child in element.childNodes if isinstance(child, Element)])
        return None

    def cloneNode(self, deep: bool | int) -> Document | None:
        if not deep:
            return None
        other = Document()
        other.implementation = self.implementation
        other.version, other.encoding, other.standalone = self.version, self.encoding, self.standalone
        for node in self.childNodes:
            copied = other._copy_doctype(node) if isinstance(node, DocumentType) else other._copy(node, True)
            other.childNodes.append(copied)
            copied.parentNode = other
        self._tell(1, other)
        return other

    def importNode(self, node: Element, deep: bool | int) -> Element:
        return self._copy_element(node, bool(deep))

    def importNode(self, node: Node, deep: bool | int) -> Node:
        if node.nodeType == 9:
            raise NotSupportedErr("cannot import document nodes")
        if node.nodeType == 10:
            raise NotSupportedErr("cannot import document type nodes")
        return self._copy(node, bool(deep))

    def _copy_doctype(self, node: DocumentType) -> DocumentType:
        other = DocumentType(node.name)
        other.publicId, other.systemId, other.ownerDocument = node.publicId, node.systemId, self
        self.doctype = other
        for notation in node.notations._all:
            copied = Notation(notation.nodeName, notation.publicId, notation.systemId)
            copied.ownerDocument = self
            other.notations._all.append(copied)
        for entity in node.entities._all:
            new = Entity(entity.nodeName, entity.publicId, entity.systemId, entity.notationName)
            new.ownerDocument = self
            other.entities._all.append(new)
        node._tell(2, other)
        return other

    def _copy_element(self, node: Element, is_deep: bool) -> Element:
        other = self.createElementNS(node.namespaceURI, node._tag)
        attributes = node._attrs
        if attributes is not None:
            for attribute in attributes.values():
                other.setAttributeNS(attribute.namespaceURI, attribute._name, attribute.value)
                same = other.getAttributeNodeNS(attribute.namespaceURI, attribute.localName)
                if same is not None:
                    same.specified = attribute.specified
        if is_deep:
            for child in node.childNodes:
                other._add(self._copy(child, True), None)
        node._tell(1, other)
        return other

    def _copy(self, node: Node, is_deep: bool) -> Node:
        if isinstance(node, Element):
            return self._copy_element(node, is_deep)
        other: Node
        if isinstance(node, Attr):
            copied = self.createAttributeNS(node.namespaceURI, node._name)
            copied.specified = True
            copied.value = node.value
            other = copied
        elif isinstance(node, CDATASection):
            other = self.createCDATASection(node._data)
        elif isinstance(node, Text):
            other = self.createTextNode(node._data)
        elif isinstance(node, Comment):
            other = self.createComment(node._data)
        elif isinstance(node, ProcessingInstruction):
            other = self.createProcessingInstruction(node._target, node._data)
        elif isinstance(node, DocumentFragment):
            other = self.createDocumentFragment()
            if is_deep:
                for child in node.childNodes:
                    other._add(self._copy(child, True), None)
        else:
            raise NotSupportedErr(f"Cannot clone node {node._shown()}")
        node._tell(1, other)
        return other

    def renameNode[N: Node](self, n: N, namespaceURI: str | None, name: str) -> N:
        self._rename(n, namespaceURI, name)
        return n

    def _rename(self, node: Node, space: str | None, name: str) -> None:
        owner = node.ownerDocument
        if owner is not self:
            found = "None" if owner is None else owner._shown()
            raise WrongDocumentErr(
                f"cannot rename nodes from other documents;\nexpected {self._shown()},\nfound {found}"
            )
        if node.nodeType not in (1, 2):
            raise NotSupportedErr("renameNode() only applies to element and attribute nodes")
        prefix: str | None = None
        local: str | None = None
        if space is not None:
            prefix, local = _parts_of_name(name)
            if prefix == "xmlns" and space != _XMLNS:
                raise NamespaceErr("illegal use of 'xmlns' prefix")
            if name == "xmlns" and space != _XMLNS and node.nodeType == 2:
                raise NamespaceErr("illegal use of the 'xmlns' attribute")
        if isinstance(node, Element):
            node._prefix, node._local, node.namespaceURI, node._tag = prefix, local, space, name
        elif isinstance(node, Attr):
            element, is_id = node.ownerElement, node._is_id
            if element is not None:
                element.removeAttributeNode(node)
            node.prefix = prefix
            node._local, node.namespaceURI, node._name = local, space, name
            if element is not None:
                element.setAttributeNode(node)
                node._is_id = is_id

    def writexml(
        self, writer: _Writes, indent: str = "", addindent: str = "", newl: str = "", encoding: str | None = None,
        standalone: bool | None = None,
    ) -> None:
        more = "" if encoding is None else f'encoding="{encoding}"'
        if standalone is not None:
            more = f'{more}{" " if more else ""}standalone="{"yes" if standalone else "no"}"'
        writer.write(f'<?xml version="1.0" {more}?>{newl}')
        for node in self.childNodes:
            node.writexml(writer, indent, addindent, newl)

    def _write_all(
        self, writer: _Writes, addindent: str, newl: str, encoding: str | None, standalone: bool | None,
    ) -> None:
        self.writexml(writer, "", addindent, newl, encoding, standalone)

    def saveXML(self, snode: Node | None) -> str:
        if snode is None:
            snode = self
        elif snode.ownerDocument is not self:
            raise WrongDocumentErr()
        return snode.toxml()

class Options:
    __module__ = "xml.dom.xmlbuilder"

    def __init__(self) -> None:
        self.namespaces = True
        self.namespace_declarations = True
        self.validation = False
        self.external_parameter_entities = True
        self.external_general_entities = True
        self.external_dtd_subset = True
        self.validate_if_schema = False
        self.validate = False
        self.datatype_normalization = False
        self.create_entity_ref_nodes = True
        self.entities = True
        self.whitespace_in_element_content = True
        self.cdata_sections = True
        self.comments = True
        self.charset_overrides_xml_encoding = True
        self.infoset = False
        self.supported_mediatypes_only = False

_with_spaces = Options()

# Builds the tree while it reads. Texts are joined until something else comes.
class _TreeReader(_Reader):
    def __init__(self, options: Options) -> None:
        super().__init__(None, " " if options.namespaces else None)
        self._in_lines = True
        self._with_prefixes = True
        self._expands = True
        self._options = options
        self._document = Document()
        self._here: Node = self._document
        self._spaces_here: list[tuple[str | None, str | None]] = []
        self._texts: list[str] = []
        self._is_cdata = False
        # What is between the brackets of the doctype, as it is written there.
        self._subset: list[str] | None = None
        self._described = ElementInfo("")

    def _flush(self) -> None:
        if self._texts:
            node = CDATASection() if self._is_cdata and self._options.cdata_sections else Text()
            node._data = "".join(self._texts)
            self._texts.clear()
            self._place_node(node)

    def _place_node(self, node: Node) -> None:
        node.ownerDocument = self._document
        self._here._link(node)

    def _xml(self, version: str, encoding: str | None, is_alone: int) -> bool:
        self._document.version = version
        self._document.encoding = encoding
        if is_alone >= 0:
            self._document.standalone = is_alone == 1
        return True

    def _starts_doctype(self, name: str, system: str | None, public: str | None, has_more: bool) -> bool:
        doctype = DocumentType(None)
        doctype.name, doctype.publicId, doctype.systemId = name, public, system
        self._place_node(doctype)
        self._document.doctype = doctype
        if has_more:
            self._subset = []
        return True

    def _ends_doctype(self) -> bool:
        subset, doctype = self._subset, self._document.doctype
        if subset is not None and doctype is not None:
            inside = "".join(subset).rpartition("]")[0]
            doctype.internalSubset = inside.replace("\r\n", "\n").replace("\r", "\n")
        self._subset = None
        return True

    def _other(self, text: str) -> None:
        if self._subset is not None:
            self._subset.append(text)

    def _declares_entity(self, entity: _Entity) -> bool:
        doctype = self._document.doctype
        if not entity.is_parameter and doctype is not None and self._options.entities:
            node = Entity(entity.name, entity.public, entity.system, entity.notation)
            node.ownerDocument = self._document
            value = entity.value
            if value is not None:
                node.childNodes.append(self._document.createTextNode(value))
            doctype.entities._all.append(node)
        return False

    def _declares_notation(self, name: str, system: str | None, public: str | None) -> bool:
        doctype = self._document.doctype
        if doctype is not None:
            node = Notation(name, public, system)
            node.ownerDocument = self._document
            doctype.notations._all.append(node)
        return False

    def _info(self, name: str) -> ElementInfo:
        infos = self._document._infos
        if name not in infos:
            infos[name] = ElementInfo(name)
        return infos[name]

    def _declares_element(self, name: str) -> bool:
        self._described = self._info(name)
        return False

    def _holds(self, model: str) -> None:
        self._described._is_empty = model == "EMPTY"
        self._described._has_only_elements = model != "#PCDATA"

    def _declares_attribute(
        self, element: str, name: str, kind: str, default: str | None, is_required: bool,
    ) -> bool:
        self._info(element)._types.setdefault(name, kind)
        return False

    def _comment(self, text: str) -> bool:
        if self._subset is not None:
            return False
        if self._options.comments:
            self._flush()
            self._place_node(Comment(text))
        return True

    def _instruction(self, target: str, text: str) -> bool:
        if self._subset is not None:
            return False
        self._flush()
        self._place_node(ProcessingInstruction(target, text))
        return True

    def _text(self, text: str) -> bool:
        self._texts.append(text)
        return True

    def _starts_cdata(self) -> bool:
        if self._options.cdata_sections:
            self._flush()
            self._is_cdata = True
        return True

    def _ends_cdata(self) -> bool:
        if self._options.cdata_sections:
            self._flush()
            self._is_cdata = False
        return True

    def _starts_space(self, prefix: str | None, uri: str | None) -> None:
        self._spaces_here.append((prefix, uri))

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        self._flush()
        space, local, prefix = self._parts(name)
        node = Element(f"{prefix}:{local}" if prefix else local, space, prefix, local)
        self._place_node(node)
        self._here = node
        for start, uri in self._spaces_here:
            if self._options.namespace_declarations:
                new = Attr(f"xmlns:{start}", _XMLNS, start, "xmlns") if start else Attr("xmlns", _XMLNS, "xmlns")
                self._place_attribute(node, new, uri or "")
        self._spaces_here.clear()
        for key, value in attributes[:specified]:
            space, local, prefix = self._parts(key)
            new = Attr(f"{prefix}:{local}" if prefix else local, space, local, prefix)
            self._place_attribute(node, new, value)
        return True

    def _place_attribute(self, node: Element, new: Attr, value: str) -> None:
        new._text = value
        new.ownerDocument = self._document
        node._put(new)

    # A name comes as its namespace, itself and its prefix.
    def _parts(self, name: str) -> tuple[str | None, str, str | None]:
        parts = name.split(" ") if self._options.namespaces else [name]
        if len(parts) == 3:
            return parts[0], parts[1], parts[2]
        return (parts[0], parts[1], None) if len(parts) == 2 else (None, name, None)

    def _closes(self, name: str) -> bool:
        self._flush()
        above = self._here.parentNode
        assert above is not None
        self._here = above
        return True

    def _skips(self, name: str, is_parameter: bool) -> bool:
        return True

    def _refers(self, names: str | None, system: str | None, public: str | None) -> int:
        return 1

    def _read_all(self, source: _Reads | None, data: str | bytes) -> Document:
        try:
            if source is not None:
                while data := source.read(16384):
                    self._take(data, False)
            self._take(data, True)
        except _Broken as broken:
            raise _expat_error(self, broken.code) from None
        return self._document

def _parse_file(file: StrPath | _Reads, options: Options) -> Document:
    if isinstance(file, str):
        with open(file, "rb") as source:
            return _TreeReader(options)._read_all(source, b"")
    return _TreeReader(options)._read_all(file, "")

def _parse_text(text: str | bytes, options: Options) -> Document:
    return _TreeReader(options)._read_all(None, text)

class DOMInputSource:
    __module__ = "xml.dom.xmlbuilder"

    def __init__(self) -> None:
        self.byteStream: _Reads | None = None
        self.characterStream: _Reads | None = None
        self.stringData: str | None = None
        self.encoding: str | None = None
        self.publicId: str | None = None
        self.systemId: str | None = None
        self.baseURI: str | None = None

class DOMBuilderFilter:
    __module__ = "xml.dom.xmlbuilder"
    FILTER_ACCEPT = 1
    FILTER_REJECT = 2
    FILTER_SKIP = 3
    FILTER_INTERRUPT = 4
    whatToShow = 0xFFFFFFFF

    def acceptNode(self, element: Node) -> int:
        return 1

    def startContainer(self, element: Node) -> int:
        return 1

class DOMEntityResolver:
    __module__ = "xml.dom.xmlbuilder"

    def resolveEntity(self, publicId: str | None, systemId: str) -> DOMInputSource:
        RefuseLater(":" not in systemId, "XML from an address")
        raise ValueError(f"unknown url type: {systemId!r}")

# The features that can be turned on, those that can be turned off, and all that there are.
_CAN_BE_ON = (
    "namespaces", "namespace_declarations", "external_parameter_entities", "external_general_entities",
    "create_entity_ref_nodes", "entities", "whitespace_in_element_content", "cdata_sections", "comments",
    "charset_overrides_xml_encoding", "infoset",
)
_CAN_BE_OFF = (*_CAN_BE_ON, "validation", "validate_if_schema", "supported_mediatypes_only")
_FEATURES = (*_CAN_BE_OFF, "external_dtd_subset", "validate", "datatype_normalization")

class DOMBuilder:
    __module__ = "xml.dom.xmlbuilder"
    ACTION_REPLACE = 1
    ACTION_APPEND_AS_CHILDREN = 2
    ACTION_INSERT_AFTER = 3
    ACTION_INSERT_BEFORE = 4

    def __init__(self) -> None:
        self._options = Options()
        self.entityResolver: DOMEntityResolver | None = None
        self.errorHandler: object = None
        self.filter: DOMBuilderFilter | None = None

    def setFeature(self, name: str, state: bool | int) -> None:
        name = name.lower().replace("-", "_")
        if name not in _FEATURES:
            raise NotFoundErr(f"unknown feature: {name!r}")
        if not self.canSetFeature(name, state):
            raise NotSupportedErr(f"unsupported feature: {name!r}")
        is_on, options = bool(state), self._options
        if name == "infoset" and is_on:
            options.namespace_declarations = options.validate_if_schema = options.create_entity_ref_nodes = False
            options.entities = options.cdata_sections = False
            options.datatype_normalization = options.whitespace_in_element_content = True
            options.comments = options.charset_overrides_xml_encoding = True
        elif name == "namespaces":
            options.namespaces = is_on
        elif name == "namespace_declarations":
            options.namespace_declarations = is_on
        elif name == "external_parameter_entities":
            options.external_parameter_entities = is_on
        elif name == "external_general_entities":
            options.external_general_entities = is_on
        elif name == "create_entity_ref_nodes":
            options.create_entity_ref_nodes = is_on
        elif name == "entities":
            options.entities = is_on
        elif name == "whitespace_in_element_content":
            options.whitespace_in_element_content = is_on
        elif name == "cdata_sections":
            options.cdata_sections = is_on
        elif name == "comments":
            options.comments = is_on
        elif name == "charset_overrides_xml_encoding":
            options.charset_overrides_xml_encoding = is_on

    def supportsFeature(self, name: str) -> bool:
        return name.lower().replace("-", "_") in _FEATURES

    def canSetFeature(self, name: str, state: bool | int) -> bool:
        return name.lower().replace("-", "_") in (_CAN_BE_ON if state else _CAN_BE_OFF)

    def getFeature(self, name: str) -> bool:
        name = name.lower().replace("-", "_")
        options = self._options
        known = {
            "namespaces": options.namespaces,
            "namespace_declarations": options.namespace_declarations,
            "validation": options.validation,
            "infoset": options.infoset,
            "external_parameter_entities": options.external_parameter_entities,
            "external_general_entities": options.external_general_entities,
            "external_dtd_subset": options.external_dtd_subset,
            "validate_if_schema": options.validate_if_schema,
            "validate": options.validate,
            "datatype_normalization": options.datatype_normalization,
            "create_entity_ref_nodes": options.create_entity_ref_nodes,
            "entities": options.entities,
            "whitespace_in_element_content": options.whitespace_in_element_content,
            "cdata_sections": options.cdata_sections,
            "comments": options.comments,
            "charset_overrides_xml_encoding": options.charset_overrides_xml_encoding,
            "supported_mediatypes_only": options.supported_mediatypes_only,
        }
        if name not in known:
            raise NotFoundErr(f"feature {name!r} not known")
        return known[name]

    def parseURI(self, uri: str) -> Document:
        (self.entityResolver or DOMEntityResolver()).resolveEntity(None, uri)
        raise ValueError(f"unknown url type: {uri!r}")

    def parse(self, input: DOMInputSource) -> Document:
        RefuseLater(self.filter is None, "a filter for the nodes of a document")
        RefuseLater(self._options.whitespace_in_element_content, "leaving out the space between elements")
        source = input.byteStream
        if source is None and input.systemId:
            return self.parseURI(input.systemId)
        if source is None:
            raise AttributeError("'NoneType' object has no attribute 'read'")
        return _parse_file(source, self._options)

    def parseWithContext(self, input: DOMInputSource, cnode: Node | None, action: int) -> Document:
        if action not in (1, 2, 3, 4):
            raise ValueError("not a legal action")
        raise NotImplementedError("Haven't written this yet...")

# What programs add to the implementations that they can ask for by name.
registered: dict[str, Callable[[], DOMImplementation]] = {}
well_known_implementations = {"minidom": "xml.dom.minidom", "4DOM": "xml.dom.DOMImplementation"}

def registerDOMImplementation(name: str, factory: Callable[[], DOMImplementation]) -> None:
    registered[name] = factory

def getDOMImplementation(
    name: str | None = None, features: str | list[tuple[str, str | None]] | None = None,
) -> DOMImplementation:
    if name:
        if name == "minidom":
            return _implementation
        RefuseLater(name in registered or name != "4DOM", "this kind of document")
        return registered[name]()
    if "PYTHON_DOM" in os.environ and os.environ["PYTHON_DOM"] != "minidom":
        return getDOMImplementation(os.environ["PYTHON_DOM"])
    wanted: list[tuple[str, str | None]] = []
    if isinstance(features, str):
        wanted = _features_in(features)
    elif features is not None:
        wanted = features
    for make in registered.values():
        if _has_all(made := make(), wanted):
            return made
    if _has_all(_implementation, wanted):
        return _implementation
    raise ImportError("no suitable DOM implementation found")

def _has_all(implementation: DOMImplementation, features: list[tuple[str, str | None]]) -> bool:
    return all(implementation.hasFeature(name, version) for name, version in features)

# "core 2.0 xml" as names with their versions.
def _features_in(text: str) -> list[tuple[str, str | None]]:
    found: list[tuple[str, str | None]] = []
    parts = text.split()
    at = 0
    while at < len(parts):
        name = parts[at]
        if name[0] in "0123456789":
            raise ValueError(f"bad feature name: {name!r}")
        at += 1
        version: str | None = None
        if at < len(parts) and parts[at][0] in "0123456789":
            version = parts[at]
            at += 1
        found.append((name, version))
    return found
