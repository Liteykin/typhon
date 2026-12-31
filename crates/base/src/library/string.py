# Later: Template.pattern Template.flags
import re
from collections.abc import Iterable, Iterator, Mapping, Sequence
from typing import Any

whitespace = " \t\n\r\v\f"
ascii_lowercase = "abcdefghijklmnopqrstuvwxyz"
ascii_uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
ascii_letters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
digits = "0123456789"
hexdigits = "0123456789abcdefABCDEF"
octdigits = "01234567"
punctuation = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~"
printable = digits + ascii_letters + punctuation + " \t\n\r\v\f"

def capwords(s: str, sep: str | None = None) -> str:
    return (sep if sep else " ").join([word.capitalize() for word in s.split(sep)])

class Template:
    delimiter: str = "$"
    idpattern: str = "(?a:[_a-z][_a-z0-9]*)"
    braceidpattern: str | None = None
    flags: re.RegexFlag | int | None = None
    pattern: str | None = None

    def __init__(self, template: str) -> None:
        self.template = template

    def _compiled(self) -> re.Pattern:
        text = self.pattern
        if text is None:
            mark, braced = re.escape(self.delimiter), self.braceidpattern or self.idpattern
            text = (f"{mark}(?:(?P<escaped>{mark})|(?P<named>{self.idpattern}\n)|"
                    f"{{(?P<braced>{braced}\n)}}|(?P<invalid>))")
        flags = self.flags
        given = re.IGNORECASE if flags is None else flags
        return re.compile(text, re.VERBOSE | given)

    def _invalid(self, at: int) -> ValueError:
        lines = self.template[:at].splitlines(keepends=True)
        line, column = max(len(lines), 1), at - len("".join(lines[:-1])) if lines else 1
        return ValueError(f"Invalid placeholder in string: line {line}, col {column}")

    def _filled(self, values: Any, more: dict[str, Any], is_safe: bool) -> str:
        def put(found: re.Match) -> str:
            name = _name_in(found)
            whole: str = found.group()
            if name:
                if name in more:
                    return str(more[name])
                if not is_safe:
                    return str(values[name])
                try:
                    return str(values[name])
                except KeyError:
                    return whole
            if _has(found, "escaped"):
                return self.delimiter
            if not _has(found, "invalid"):
                raise ValueError("Unrecognized named group in pattern", found.re)
            if is_safe:
                return whole
            raise self._invalid(found.start("invalid"))
        return self._compiled().sub(put, self.template)

    def substitute(self, mapping: Any = {}, /, **kws: Any) -> str:
        return self._filled(mapping, kws, False)

    def safe_substitute(self, mapping: Any = {}, /, **kws: Any) -> str:
        return self._filled(mapping, kws, True)

    def is_valid(self) -> bool:
        for found in self._compiled().finditer(self.template):
            if _has(found, "invalid"):
                return False
            if not (_has(found, "named") or _has(found, "braced") or _has(found, "escaped")):
                raise ValueError("Unrecognized named group in pattern", found.re)
        return True

    def get_identifiers(self) -> list[str]:
        names: list[str] = []
        for found in self._compiled().finditer(self.template):
            name = _name_in(found)
            if name and name not in names:
                names.append(name)
            elif not name and not _has(found, "invalid") and not _has(found, "escaped"):
                raise ValueError("Unrecognized named group in pattern", found.re)
        return names

def _has(found: re.Match, name: str) -> bool:
    return found.start(name) >= 0

def _name_in(found: re.Match) -> str:
    named: str | None = found.group("named")
    if named:
        return named
    braced: str | None = found.group("braced")
    return braced or ""

class Formatter:
    # What the arguments were before they became a sequence.
    _kind: str = "list"

    def format(self, format_string: str, /, *args: Any, **kwargs: Any) -> str:
        return self.vformat(format_string, args, kwargs)

    def vformat(self, format_string: str, args: tuple[Any, ...], kwargs: Mapping[str, Any]) -> str:
        self._kind = "tuple"
        return self._used(format_string, args, kwargs)

    def vformat(self, format_string: str, args: Sequence[Any], kwargs: Mapping[str, Any]) -> str:
        self._kind = "list"
        return self._used(format_string, args, kwargs)

    def _used(self, format_string: str, args: Sequence[Any], kwargs: Mapping[str, Any]) -> str:
        used: set[int | str] = set()
        result = self._vformat(format_string, args, kwargs, used, 2, 0)[0]
        self.check_unused_args(used, args, kwargs)
        return result

    # A `next` of -1 says that some place had a number.
    def _vformat(self, format_string: str, args: Sequence[Any], kwargs: Mapping[str, Any], used: set[int | str],
                 depth: int, next: int) -> tuple[str, int]:
        if depth < 0:
            raise ValueError("Max string recursion exceeded")
        result: list[str] = []
        for text, name, how, conversion in self.parse(format_string):
            if text:
                result.append(text)
            if name is None:
                continue
            first = _split_name(name)[0]
            if first == "":
                if next < 0:
                    raise ValueError("cannot switch from manual field specification to automatic field numbering")
                name = str(next) + name
                next += 1
            elif isinstance(first, int):
                if next > 0:
                    raise ValueError("cannot switch from automatic field numbering to manual field specification")
                next = -1
            value, origin = self.get_field(name, args, kwargs)
            used.add(origin)
            value = self.convert_field(value, conversion)
            how, next = self._vformat(how or "", args, kwargs, used, depth - 1, next)
            result.append(self.format_field(value, how))
        return "".join(result), next

    def get_value(self, key: int | str, args: Sequence[Any], kwargs: Mapping[str, Any]) -> Any:
        if not isinstance(key, int):
            return kwargs[key]
        if not -len(args) <= key < len(args):
            raise IndexError(f"{self._kind} index out of range")
        return args[key]

    def check_unused_args(self, used_args: set[int | str], args: Sequence[Any], kwargs: Mapping[str, Any]) -> None:
        pass

    def format_field(self, value: Any, format_spec: str) -> str:
        return format(value, format_spec)

    def convert_field(self, value: Any, conversion: str | None) -> Any:
        if conversion is None:
            return value
        if conversion == "s":
            return str(value)
        if conversion == "r":
            return repr(value)
        if conversion == "a":
            return ascii(value)
        raise ValueError(f"Unknown conversion specifier {conversion}")

    def parse(self, format_string: str) -> Iterable[tuple[str, str | None, str | None, str | None]]:
        return _fields(format_string)

    def get_field(self, field_name: str, args: Sequence[Any], kwargs: Mapping[str, Any]) -> tuple[Any, int | str]:
        first, rest = _split_name(field_name)
        value = self.get_value(first, args, kwargs)
        for is_attribute, part in _parts(rest):
            value = getattr(value, str(part)) if is_attribute else value[part]
        return value, first

# The parts of a text for `format`: some text, and the name, the format and the conversion that follow.
def _fields(template: str) -> Iterator[tuple[str, str | None, str | None, str | None]]:
    at, size = 0, len(template)
    while at < size:
        start = at
        while at < size and template[at] not in "{}":
            at += 1
        if at == size:
            yield template[start:], None, None, None
            return
        brace = template[at]
        at += 1
        if template[at:at + 1] == brace:
            yield template[start:at], None, None, None
            at += 1
            continue
        if at == size or brace == "}":
            raise ValueError(f"Single '{brace}' encountered in format string")
        text, start = template[start:at - 1], at
        while at < size and template[at] not in "}:!":
            if template[at] == "{":
                raise ValueError("unexpected '{' in field name")
            if template[at] == "[":
                while at < size and template[at] != "]":
                    at += 1
            else:
                at += 1
        if at == size:
            raise ValueError("expected '}' before end of string")
        name, how = template[start:at], ""
        conversion: str | None = None
        if template[at] == "!":
            if at + 1 == size:
                raise ValueError("end of string while looking for conversion specifier")
            conversion = template[at + 1]
            at += 2
            if at == size:
                raise ValueError("unmatched '{' in format spec")
            if template[at] not in ":}":
                raise ValueError("expected ':' after conversion specifier")
        if template[at] == ":":
            start, open = at + 1, 1
            while open > 0:
                at += 1
                if at == size:
                    raise ValueError("unmatched '{' in format spec")
                open += 1 if template[at] == "{" else -1 if template[at] == "}" else 0
            how = template[start:at]
        at += 1
        yield text, name, how, conversion

def _split_name(name: str) -> tuple[int | str, str]:
    at = 0
    while at < len(name) and name[at] not in ".[":
        at += 1
    return _number_or_name(name[:at]), name[at:]

def _number_or_name(text: str) -> int | str:
    if not text.isdecimal():
        return text
    number = int(text)
    if number > 9223372036854775807:
        raise ValueError("Too many decimal digits in format string")
    return number

# What follows the first part of a name, and whether it is an attribute.
def _parts(rest: str) -> Iterator[tuple[bool, int | str]]:
    at, size = 0, len(rest)
    while at < size:
        is_attribute, start = rest[at] == ".", at + 1
        if is_attribute:
            at = start
            while at < size and rest[at] not in ".[":
                at += 1
        elif rest[at] == "[":
            at = rest.find("]", at)
            if at < 0:
                raise ValueError("Missing ']' in format string")
        else:
            raise ValueError("Only '.' or '[' may follow ']' in format field specifier")
        part = rest[start:at]
        if part == "":
            raise ValueError("Empty attribute in format string")
        at += not is_attribute
        yield is_attribute, part if is_attribute else _number_or_name(part)
