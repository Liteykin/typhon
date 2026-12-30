# Later: get_parent_map ops prepare_child prepare_descendant prepare_parent prepare_predicate prepare_self prepare_star
# Finds elements with paths. The methods of an element do the same.
from builtins.elements import Element, _find, _parts_of
from typing import Iterator

def xpath_tokenizer(pattern: str, namespaces: dict[str, str] | None = None) -> Iterator[tuple[str, str]]:
    return _parts_of(pattern, namespaces)

def iterfind(elem: Element, path: str, namespaces: dict[str, str] | None = None) -> Iterator[Element]:
    return _find(elem, path, namespaces)

def findall(elem: Element, path: str, namespaces: dict[str, str] | None = None) -> list[Element]:
    return list(_find(elem, path, namespaces))

def find(elem: Element, path: str, namespaces: dict[str, str] | None = None) -> Element | None:
    for found in _find(elem, path, namespaces):
        return found
    return None

def findtext(
    elem: Element, path: str, default: str | None = None, namespaces: dict[str, str] | None = None,
) -> str | None:
    for found in _find(elem, path, namespaces):
        return found.text or ""
    return default
