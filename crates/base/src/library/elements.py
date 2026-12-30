# The elements of an XML document, and the paths that find them.
from builtins.functions import _Iterator, _iter
from builtins.values import slice
from typing import Iterable, Iterator

def RefuseLater(allowed: bool, text: str) -> None: ...

class QName:
    __module__ = "xml.etree.ElementTree"

    def __init__(self, text_or_uri: str, tag: str | None = None) -> None:
        self.text = f"{{{text_or_uri}}}{tag}" if tag else text_or_uri

    def __str__(self) -> str:
        return self.text

    def __repr__(self) -> str:
        return f"<QName {self.text!r}>"

    def __hash__(self) -> int:
        return hash(self.text)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, str):
            return self.text == other
        return isinstance(other, QName) and self.text == other.text

    def __lt__(self, other: str | QName) -> bool:
        return self.text < _text_of(other)

    def __le__(self, other: str | QName) -> bool:
        return self.text <= _text_of(other)

    def __gt__(self, other: str | QName) -> bool:
        return self.text > _text_of(other)

    def __ge__(self, other: str | QName) -> bool:
        return self.text >= _text_of(other)

def _text_of(name: str | QName) -> str:
    return name if isinstance(name, str) else name.text

# What stands for the tag of a comment and of a processing instruction. No name has such a letter.
_COMMENT = "\0comment"
_INSTRUCTION = "\0instruction"

class Element:
    __module__ = "xml.etree.ElementTree"

    def __init__(self, tag: str | QName, /, attrib: dict[str, str] = {}, **extra: str) -> None:
        self._tag = _text_of(tag)
        self.attrib: dict[str, str] = {**attrib, **extra}
        self.text: str | None = None
        self.tail: str | None = None
        self._children: list[Element] = []

    @property
    def tag(self) -> str:
        RefuseLater(self._tag[:1] != "\0", "the `tag` of a comment or a processing instruction is not supported yet")
        return self._tag

    @tag.setter
    def tag(self, value: str | QName) -> None:
        self._tag = _text_of(value)

    def __repr__(self) -> str:
        return f"<Element {self.tag!r} at {hex(id(self))}>"

    def __len__(self) -> int:
        return len(self._children)

    def __iter__(self) -> Iterator[Element]:
        return iter(self._children)

    def __getitem__(self, key: int) -> Element:
        size = len(self._children)
        if key >= size or key < -size:
            raise IndexError("child index out of range")
        return self._children[key]

    def __getitem__(self, key: slice) -> list[Element]:
        start, stop, step = key.indices(len(self._children))
        return [self._children[place] for place in range(start, stop, step)]

    def __setitem__(self, key: int, value: Element) -> None:
        size = len(self._children)
        if key >= size or key < -size:
            raise IndexError("child assignment index out of range")
        self._children[key] = value

    def __setitem__(self, key: slice, value: Iterable[Element]) -> None:
        start, stop, step = key.indices(len(self._children))
        new = list(value)
        if step == 1:
            self._children[start:max(start, stop)] = new
            return
        places = list(range(start, stop, step))
        if len(new) != len(places):
            raise ValueError(f"attempt to assign sequence of size {len(new)} to extended slice of size {len(places)}")
        for number, place in enumerate(places):
            self._children[place] = new[number]

    def __delitem__(self, key: int) -> None:
        size = len(self._children)
        if key >= size or key < -size:
            raise IndexError("child assignment index out of range")
        del self._children[key]

    def __delitem__(self, key: slice) -> None:
        start, stop, step = key.indices(len(self._children))
        if step == 1:
            del self._children[start:max(start, stop)]
            return
        for place in sorted(range(start, stop, step), reverse=True):
            del self._children[place]

    def _copy(self) -> Element:
        copy = Element(self._tag, self.attrib)
        copy.text, copy.tail = self.text, self.tail
        copy._children = self._children[:]
        return copy

    def makeelement(self, tag: str, attrib: dict[str, str], /) -> Element:
        return Element(tag, attrib)

    def append(self, subelement: Element, /) -> None:
        self._children.append(subelement)

    def extend(self, elements: Iterable[Element], /) -> None:
        self._children.extend(elements)

    def insert(self, index: int, subelement: Element, /) -> None:
        self._children.insert(index, subelement)

    def remove(self, subelement: Element, /) -> None:
        for place, child in enumerate(self._children):
            if child is subelement:
                del self._children[place]
                return
        raise ValueError(f"{subelement!r} not in {self!r}")

    def clear(self) -> None:
        self.attrib = {}
        self.text = self.tail = None
        self._children = []

    def get(self, key: str | QName) -> str | None:
        return self.attrib.get(_text_of(key))

    def get(self, key: str | QName, default: str) -> str:
        return self.attrib.get(_text_of(key), default)

    def get(self, key: str | QName, default: str | None) -> str | None:
        found = self.attrib.get(_text_of(key))
        return default if found is None else found

    def set(self, key: str | QName, value: str | QName, /) -> None:
        self.attrib[_text_of(key)] = _text_of(value)

    def keys(self) -> list[str]:
        return list(self.attrib)

    def items(self) -> list[tuple[str, str]]:
        return list(self.attrib.items())

    def iter(self, tag: str | QName | None = None) -> Iterator[Element]:
        wanted = "*" if tag is None else _text_of(tag)
        if wanted == "*" or wanted == self._tag:
            yield self
        elements, places = [self], [0]
        while elements:
            place = places[-1]
            children = elements[-1]._children
            if place == len(children):
                elements.pop()
                places.pop()
                continue
            places[-1] += 1
            child = children[place]
            if wanted == "*" or wanted == child._tag:
                yield child
            elements.append(child)
            places.append(0)

    def itertext(self) -> Iterator[str]:
        if self.text and self._tag[:1] != "\0":
            yield self.text
        elements, places = [self], [0]
        while elements:
            element = elements[-1]
            place = places[-1]
            if place == len(element._children):
                elements.pop()
                places.pop()
                if elements and element.tail:
                    yield element.tail
                continue
            places[-1] += 1
            child = element._children[place]
            if child.text and child._tag[:1] != "\0":
                yield child.text
            elements.append(child)
            places.append(0)

    def iterfind(self, path: str, namespaces: dict[str, str] | None = None) -> Iterator[Element]:
        return _find(self, path, namespaces)

    def findall(self, path: str, namespaces: dict[str, str] | None = None) -> list[Element]:
        return list(_search(self, path, namespaces))

    def find(self, path: str, namespaces: dict[str, str] | None = None) -> Element | None:
        for found in _search(self, path, namespaces):
            return found
        return None

    def findtext(self, path: str) -> str | None:
        return _find_text(self, path, None, None)

    def findtext(self, path: str, default: str, namespaces: dict[str, str] | None = None) -> str:
        return _find_text(self, path, default, namespaces) or ""

    def findtext(
        self, path: str, default: str | None = None, namespaces: dict[str, str] | None = None,
    ) -> str | None:
        return _find_text(self, path, default, namespaces)

def _find_text(
    element: Element, path: str, default: str | None, namespaces: dict[str, str] | None,
) -> str | None:
    for found in _search(element, path, namespaces):
        return found.text or ""
    return default

# What isn't more than the name of a child is compared as it is, whatever is in it.
def _is_name(path: str) -> bool:
    if len(path) > 2 and (path[:3] == "{*}" or path[:2] == "{}" or path[-2:] == "}*"):
        return False
    is_inside = False
    for letter in path:
        if letter in "{}":
            is_inside = letter == "{"
        elif letter in "/*[@." and not is_inside:
            return False
    return True

def _search(element: Element, path: str, namespaces: dict[str, str] | None) -> Iterator[Element]:
    if namespaces is None and _is_name(path):
        for child in element._children:
            if child._tag == path:
                yield child
    else:
        yield from _find(element, path, namespaces)

# The parts of a path: signs and quoted texts, or a name with an empty sign. A space is an empty name.
def _parts_of(path: str, namespaces: dict[str, str] | None) -> Iterator[tuple[str, str]]:
    default = "" if namespaces is None else namespaces.get("", "")
    is_attribute = False
    at = 0
    while at < len(path):
        letter = path[at]
        if letter in "'\"" and path.find(letter, at + 1) > 0:
            end = path.find(letter, at + 1) + 1
            yield path[at:end], ""
        elif letter in "/.*:[]()@=!":
            two = path[at:at + 2]
            end = at + 1 + (two in ("::", "//", "..", "()", "!="))
            if letter == "!" and two != "!=":
                at += 1
                continue
            yield path[at:end], ""
        elif letter.isspace():
            end = at
            while path[end:end + 1].isspace():
                end += 1
            yield "", ""
        else:
            end = at
            close = path.find("}", at)
            if letter == "{" and close > at + 1 and _name_end(path, close + 1) > close + 1:
                end = close + 1
            end = _name_end(path, end)
            name = path[at:end]
            if name[0] != "{" and ":" in name:
                prefix, _, name = name.partition(":")
                if not namespaces or prefix not in namespaces:
                    raise SyntaxError(f"prefix {prefix!r} not found in prefix map")
                name = f"{{{namespaces[prefix]}}}{name}"
            elif name[0] != "{" and default and not is_attribute:
                name = f"{{{default}}}{name}"
            yield "", name
            at, is_attribute = end, False
            continue
        is_attribute = path[at:end] == "@"
        at = end

def _name_end(path: str, at: int) -> int:
    while at < len(path) and path[at] not in "/[]()@!=" and not path[at].isspace():
        at += 1
    return at

def _is_number(text: str) -> bool:
    return text.removeprefix("-").isdecimal()

class _Step:
    def __init__(self, kind: str, name: str = "", value: str | None = None, is_other: bool = False) -> None:
        self._kind = kind
        # `{}name` is the same as `name`, and `{*}` is any namespace or none.
        self._name = name[2:] if name[:2] == "{}" and name != "{}*" else name
        self._value = value
        self._is_other = is_other
        self._place = 0

    def _fits(self, child: Element) -> bool:
        name = self._name
        tag = child._tag
        if name == "*":
            return True
        if name[:3] == "{*}":
            if name == "{*}*":
                return tag[:1] != "\0"
            return tag == name[3:] or tag[:1] == "{" and tag.endswith(name[2:])
        if name[-2:] == "}*":
            return tag[:1] not in ("{", "\0") if name == "{}*" else tag.startswith(name[:-1])
        return tag == name

    def _is_text(self, element: Element) -> bool:
        return ("".join(element.itertext()) == self._value) != self._is_other

    def _is_kept(self, element: Element, top: _Top) -> bool:
        match self._kind:
            case "@":
                found = element.attrib.get(self._name)
                return found is not None and (self._value is None or (found == self._value) != self._is_other)
            case "has":
                if self._value is None:
                    return element.find(self._name) is not None
                return any(self._is_text(child) for child in element.findall(self._name))
            case "text":
                return self._is_text(element)
        parent = top._parent_of(element)
        if parent is None:
            return False
        alike = [child for child in parent._children if child._tag == element._tag]
        place = self._place
        return -len(alike) <= place < len(alike) and alike[place] is element

    def _follow(self, found: _Iterator[Element], top: _Top) -> Iterator[Element]:
        match self._kind:
            case "child":
                for element in found:
                    for child in element._children:
                        if self._fits(child):
                            yield child
            case "below":
                name = self._name if self._name[-2:] != "}*" and self._name[:3] != "{*}" else "*"
                for element in found:
                    for child in element.iter(name):
                        if child is not element and self._fits(child):
                            yield child
            case ".":
                yield from found
            case "..":
                seen: dict[int, Element] = {}
                for element in found:
                    parent = top._parent_of(element)
                    if parent is not None and id(parent) not in seen:
                        seen[id(parent)] = parent
                        yield parent
            case _:
                for element in found:
                    if self._is_kept(element, top):
                        yield element

# Where a search starts, and the parent of each element below it.
class _Top:
    def __init__(self, element: Element) -> None:
        self._element = element
        self._parents: dict[int, Element] | None = None

    def _parent_of(self, element: Element) -> Element | None:
        parents = self._parents
        if parents is None:
            parents = {id(child): parent for parent in self._element.iter() for child in parent._children}
            self._parents = parents
        return parents.get(id(element))

def _next(parts: _Iterator[tuple[str, str]]) -> tuple[str, str]:
    for part in parts:
        return part
    raise TypeError("'NoneType' object is not callable")

# A condition in brackets, without the first one.
def _condition(parts: _Iterator[tuple[str, str]]) -> _Step:
    form = ""
    names: list[str] = []
    while True:
        sign, name = _next(parts)
        if sign == "]":
            break
        if not sign and not name:
            continue
        if sign[:1] in ("'", '"'):
            sign, name = "'", sign[1:-1]
        form += sign or "-"
        names.append(name)
    is_other = "!=" in form
    match form.replace("!=", "="):
        case "@-":
            return _Step("@", names[1])
        case "@-='":
            return _Step("@", names[1], names[-1], is_other)
        case ".='":
            return _Step("text", "", names[-1], is_other)
        case "-" if not _is_number(names[0]):
            return _Step("has", names[0])
        case "-='" if not _is_number(names[0]):
            return _Step("has", names[0], names[-1], is_other)
        case "-" | "-()" | "-()-":
            step = _Step("place")
            if form == "-":
                step._place = int(names[0]) - 1
                if step._place < 0:
                    raise SyntaxError("XPath position >= 1 expected")
                return step
            if names[0] != "last":
                raise SyntaxError("unsupported function")
            step._place = -1
            if form == "-()-":
                if not _is_number(names[2].replace("+", "-")):
                    raise SyntaxError("unsupported expression")
                step._place = int(names[2]) - 1
                if step._place > -2:
                    raise SyntaxError("XPath offset from last() must be negative")
            return step
    raise SyntaxError("invalid predicate")

_known_paths: dict[tuple[str, ...], list[_Step]] = {}

def _steps_of(path: str, namespaces: dict[str, str] | None) -> list[_Step]:
    if path[:1] == "/":
        raise SyntaxError("cannot use absolute path on element")
    steps: list[_Step] = []
    parts: _Iterator[tuple[str, str]] = _parts_of(path, namespaces)
    can_separate = False
    for sign, name in parts:
        if sign == "/" and can_separate:
            can_separate = False
            continue
        can_separate = True
        match sign:
            case "":
                steps.append(_Step("child", name))
            case "*":
                steps.append(_Step("child", "*"))
            case "." | "..":
                steps.append(_Step(sign))
            case "[":
                steps.append(_condition(parts))
            case "//":
                sign, name = _next(parts)
                if sign and sign != "*":
                    raise SyntaxError("invalid descendant")
                steps.append(_Step("below", sign or name))
            case _:
                raise KeyError(sign)
    if not steps:
        raise TypeError("'NoneType' object is not iterable")
    return steps

def _find(element: Element, path: str, namespaces: dict[str, str] | None) -> Iterator[Element]:
    if path[-1:] == "/":
        path += "*"
    key: tuple[str, ...] = (path,)
    if namespaces:
        for prefix, uri in sorted(namespaces.items()):
            key = (*key, prefix, uri)
    if key not in _known_paths:
        if len(_known_paths) > 100:
            _known_paths.clear()
        _known_paths[key] = _steps_of(path, namespaces)
    top = _Top(element)
    found: _Iterator[Element] = _iter([element])
    for step in _known_paths[key]:
        found = step._follow(found, top)
    return found
