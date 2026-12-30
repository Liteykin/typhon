# Puts other files in the places of a tree that ask for them.
import copy
from builtins.elements import Element
from io import open
from typing import Callable
from urllib.parse import urljoin
from xml.etree.ElementTree import ElementTree, parse as _parse

XINCLUDE = "{http://www.w3.org/2001/XInclude}"
XINCLUDE_INCLUDE = XINCLUDE + "include"
XINCLUDE_FALLBACK = XINCLUDE + "fallback"
DEFAULT_MAX_INCLUSION_DEPTH = 6

class FatalIncludeError(SyntaxError): pass
class LimitedRecursiveIncludeError(FatalIncludeError): pass

def default_loader(href: str, parse: str, encoding: str | None = None) -> Element | str | None:
    if parse == "xml":
        with open(href, "rb") as file:
            return _parse(file).getroot()
    with open(href, "rb") as file:
        text = file.read().decode(encoding or "UTF-8")
    return text.replace("\r\n", "\n").replace("\r", "\n")

def include(
    elem: Element | ElementTree, loader: Callable[[str, str, str | None], Element | str | None] | None = None,
    base_url: str | None = None, max_depth: int | None = DEFAULT_MAX_INCLUSION_DEPTH,
) -> None:
    if max_depth is not None and max_depth < 0:
        raise ValueError(f"expected non-negative depth or None for 'max_depth', got {max_depth!r}")
    root = elem if isinstance(elem, Element) else elem.getroot()
    _include(root, loader or default_loader, base_url, -1 if max_depth is None else max_depth, [])

def _include(
    element: Element, load: Callable[[str, str, str | None], Element | str | None], base: str | None, depth: int,
    around: list[str],
) -> None:
    place = 0
    while place < len(element):
        child = element[place]
        if child._tag == XINCLUDE_FALLBACK:
            raise FatalIncludeError(f"xi:fallback tag must be child of xi:include ({child._tag!r})")
        if child._tag != XINCLUDE_INCLUDE:
            _include(child, load, base, depth, around)
            place += 1
            continue
        href = child.get("href", "")
        if base:
            href = urljoin(base, href)
        kind = child.get("parse", "xml")
        if kind == "xml":
            if href in around:
                raise FatalIncludeError(f"recursive include of {href}")
            if depth == 0:
                raise LimitedRecursiveIncludeError(f"maximum xinclude depth reached when including file {href}")
        elif kind != "text":
            raise FatalIncludeError(f"unknown parse type in xi:include tag ({kind!r})")
        found = load(href, kind, None if kind == "xml" else child.get("encoding"))
        if found is None:
            raise FatalIncludeError(f"cannot load {href!r} as {kind!r}")
        if isinstance(found, Element):
            new = copy.copy(found)
            _include(new, load, href, depth - 1, [*around, href])
            if child.tail:
                new.tail = (new.tail or "") + child.tail
            element[place] = new
            place += 1
            continue
        text = found + (child.tail or "")
        if place:
            before = element[place - 1]
            before.tail = (before.tail or "") + text
        else:
            element.text = (element.text or "") + text
        del element[place]
