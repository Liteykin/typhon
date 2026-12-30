# Later: Scanner template LOCALE L DEBUG RegexFlag
# The runtime finds patterns. It counts bytes, while Python counts characters. The compiler reads
# patterns that are written out, and knows from them which groups there are.
from collections.abc import Callable, Iterator
from typing import TypeAlias

def RefuseLater(allowed: bool, text: str) -> None: ...
def PatternRead(pattern: str, flags: int, into: list[int]) -> str: ...
def PatternUnpack(packed: str, into: list[int]) -> None: ...
def PatternFind(code: list[int], text: str, start: int, end: int, how: int, into: list[int]) -> int: ...
def PatternPart(text: str, start: int, end: int) -> str: ...
def PatternPlace(text: str, at: int, is_byte: int) -> int: ...
def PatternTake[T](text: str, places: list[int], first: int, count: int, other: str | None, into: list[T],
                   form: str) -> None: ...

_NAMES: tuple[str, ...] = ("", "IGNORECASE", "LOCALE", "MULTILINE", "DOTALL", "UNICODE", "VERBOSE", "DEBUG", "ASCII")

def _names(flags: int) -> str:
    return "|".join([f"re.{_NAMES[bit]}" for bit in range(1, 9) if flags >> bit & 1])

class _Flag:
    def __init__(self, value: int) -> None:
        self.value = value

    def __or__(self, other: _Flag) -> _Flag:
        return _Flag(self.value | other.value)

    def __and__(self, other: _Flag) -> _Flag:
        return _Flag(self.value & other.value)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, _Flag) and self.value == other.value

    def __hash__(self) -> int:
        return hash(self.value)

    def __bool__(self) -> bool:
        return self.value != 0

    def __repr__(self) -> str:
        return _names(self.value) or "re.NOFLAG"

NOFLAG = _Flag(0)
IGNORECASE = _Flag(2)
I = IGNORECASE
MULTILINE = _Flag(8)
M = MULTILINE
DOTALL = _Flag(16)
S = DOTALL
UNICODE = _Flag(32)
U = UNICODE
VERBOSE = _Flag(64)
X = VERBOSE
ASCII = _Flag(256)
A = ASCII

class PatternError(Exception):
    def __init__(self, msg: str, pattern: str | None = None, pos: int | None = None) -> None:
        self.msg = msg
        self.pattern = pattern
        self.pos = pos
        self.lineno: int | None = None
        self.colno: int | None = None
        if pattern is not None and pos is not None:
            line, column = pattern.count("\n", 0, pos) + 1, pos - pattern.rfind("\n", 0, pos)
            self.lineno, self.colno = line, column
            msg = f"{msg} at position {pos}"
            if "\n" in pattern:
                msg = f"{msg} (line {line}, column {column})"
        super().__init__(msg)

error: TypeAlias = PatternError

# What a match has to do, besides being somewhere.
_AT_START = 1
_WHOLE = 3
_NOT_EMPTY = 4
_END = 9223372036854775807

class Match:
    def __init__(self, pattern: Pattern, string: str, pos: int, endpos: int, places: list[int]) -> None:
        self.re = pattern
        self.string = string
        self.pos = pos
        self.endpos = endpos
        self._places = places
        last = places[-1]
        self.lastindex = last if last > 0 else None
        self.lastgroup = pattern._name(last)

    def _number(self, group: int | str) -> int:
        number = self.re.groupindex.get(group, -1) if isinstance(group, str) else group
        if not 0 <= number <= self.re.groups:
            raise IndexError("no such group")
        return number

    # The compiler makes this of `match[group]` too.
    def group[T](self, group: int | str = 0) -> T:
        found: list[T] = []
        PatternTake(self.string, self._places, self._number(group), 1, None, found, "")
        return found.pop()

    def group[T](self, group: int | str, second: int | str, *more: int | str) -> T:
        places: list[int] = []
        for one in [group, second, *more]:
            number = self._number(one)
            places += self._places[2 * number:2 * number + 2]
        found: list[T] = []
        PatternTake(self.string, places, 0, len(places) // 2, None, found, "")
        return found.pop()

    def groups[T](self, default: str | None = None) -> T:
        found: list[T] = []
        PatternTake(self.string, self._places, 1, self.re.groups, default, found, "")
        return found.pop()

    def groupdict[T](self, default: str | None = None) -> dict[str, T]:
        found: list[T] = []
        for number in self.re.groupindex.values():
            PatternTake(self.string, self._places, number, 1, default, found, "")
        return dict(zip(self.re.groupindex, found))

    def start(self, group: int | str = 0) -> int:
        return PatternPlace(self.string, self._places[2 * self._number(group)], 1)

    def end(self, group: int | str = 0) -> int:
        return PatternPlace(self.string, self._places[2 * self._number(group) + 1], 1)

    def span(self, group: int | str = 0) -> tuple[int, int]:
        return self.start(group), self.end(group)

    def expand(self, template: str) -> str:
        return _filled(self.re._template(template), self.string, self._places)

    def __repr__(self) -> str:
        found = repr(PatternPart(self.string, self._places[0], self._places[1]))
        return f"<re.Match object; span={self.span()}, match={found[:50]}>"

class Pattern:
    def __init__(self, pattern: str, flags: int, groupindex: dict[str, int], code: list[int]) -> None:
        self.pattern = pattern
        self.flags = flags
        self.groups = code[0] & 0xFFFFFFFF
        self.groupindex = groupindex
        self._code = code

    def _name(self, number: int) -> str | None:
        for name, group in self.groupindex.items():
            if group == number:
                return name
        return None

    def _places(self) -> list[int]:
        return [0] * (2 * self.groups + 3)

    def _find(self, string: str, pos: int, endpos: int, how: int) -> Match | None:
        pos, endpos = min(max(pos, 0), len(string)), min(max(endpos, 0), len(string))
        start, end = PatternPlace(string, pos, 0), PatternPlace(string, endpos, 0)
        places = self._places()
        if PatternFind(self._code, string, start, end, how, places):
            return Match(self, string, pos, endpos, places)
        return None

    def search(self, string: str, pos: int = 0, endpos: int = _END) -> Match | None:
        return self._find(string, pos, endpos, 0)

    def match(self, string: str, pos: int = 0, endpos: int = _END) -> Match | None:
        return self._find(string, pos, endpos, _AT_START)

    prefixmatch = match

    def fullmatch(self, string: str, pos: int = 0, endpos: int = _END) -> Match | None:
        return self._find(string, pos, endpos, _WHOLE)

    def finditer(self, string: str, pos: int = 0, endpos: int = _END) -> Iterator[Match]:
        pos, endpos = min(max(pos, 0), len(string)), min(max(endpos, 0), len(string))
        at, end = PatternPlace(string, pos, 0), PatternPlace(string, endpos, 0)
        places, how = self._places(), 0
        while PatternFind(self._code, string, at, end, how, places):
            at, how = places[1], _NOT_EMPTY if places[0] == places[1] else 0
            yield Match(self, string, pos, endpos, places)
            places = self._places()

    def findall[T](self, string: str, pos: int = 0, endpos: int = _END) -> list[T]:
        pos, endpos = min(max(pos, 0), len(string)), min(max(endpos, 0), len(string))
        at, end = PatternPlace(string, pos, 0), PatternPlace(string, endpos, 0)
        places, how = self._places(), 0
        found: list[T] = []
        while PatternFind(self._code, string, at, end, how, places):
            PatternTake(string, places, min(self.groups, 1), max(self.groups, 1), "", found, "")
            at, how = places[1], _NOT_EMPTY if places[0] == places[1] else 0
        return found

    def split[T](self, string: str, maxsplit: int = 0) -> list[T]:
        at, last, end = 0, 0, PatternPlace(string, len(string), 0)
        places, how, count = self._places(), 0, 0
        found: list[T] = []
        while (maxsplit == 0 or count < maxsplit) and PatternFind(self._code, string, at, end, how, places):
            found.append(PatternPart(string, last, places[0]))
            for group in range(1, self.groups + 1):
                PatternTake(string, places, group, 1, None, found, "")
            at = last = places[1]
            how = _NOT_EMPTY if places[0] == places[1] else 0
            count += 1
        found.append(PatternPart(string, last, end))
        return found

    def _change(self, repl: str, call: Callable[[Match], str] | None, string: str, count: int) -> tuple[str, int]:
        at, last, end = 0, 0, PatternPlace(string, len(string), 0)
        places, how, changed = self._places(), 0, 0
        parts: list[str] = []
        template = self._template(repl) if "\\" in repl else None
        while (count == 0 or changed < count) and PatternFind(self._code, string, at, end, how, places):
            at, how = places[1], _NOT_EMPTY if places[0] == places[1] else 0
            parts.append(PatternPart(string, last, places[0]))
            last = at
            changed += 1
            if call is not None:
                parts.append(call(Match(self, string, 0, len(string), places)))
                places = self._places()
            else:
                parts.append(repl if template is None else _filled(template, string, places))
        if changed == 0:
            return string, 0
        parts.append(PatternPart(string, last, end))
        return "".join(parts), changed

    def sub(self, repl: str, string: str, count: int = 0) -> str:
        return self._change(repl, None, string, count)[0]

    def sub(self, repl: Callable[[Match], str], string: str, count: int = 0) -> str:
        return self._change("", repl, string, count)[0]

    def subn(self, repl: str, string: str, count: int = 0) -> tuple[str, int]:
        return self._change(repl, None, string, count)

    def subn(self, repl: Callable[[Match], str], string: str, count: int = 0) -> tuple[str, int]:
        return self._change("", repl, string, count)

    # Texts, each with the group that comes after it, or -1.
    def _template(self, repl: str) -> list[tuple[str, int]]:
        parts: list[tuple[str, int]] = []
        text, at, size = "", 0, len(repl)
        while at < size:
            slash = repl.find("\\", at)
            if slash < 0:
                break
            text += repl[at:slash]
            if slash + 1 == size:
                raise PatternError("bad escape (end of pattern)", repl, slash)
            letter, group = repl[slash + 1], -1
            at = slash + 2
            if letter == "g":
                group, at = self._named_group(repl, at)
            elif letter == "0":
                while at < min(slash + 4, size) and repl[at] in "01234567":
                    at += 1
                text += chr(int(repl[slash + 1:at], 8) & 0xFF)
            elif letter in "123456789":
                if at < size and repl[at] in "0123456789":
                    at += 1
                    if letter in "01234567" and repl[at - 1] in "01234567" and at < size and repl[at] in "01234567":
                        at += 1
                digits = repl[slash + 1:at]
                if len(digits) == 3:
                    if int(digits, 8) > 0o377:
                        raise PatternError(f"octal escape value \\{digits} outside of range 0-0o377", repl, slash)
                    text += chr(int(digits, 8))
                else:
                    group = int(digits)
                    if group > self.groups:
                        raise PatternError(f"invalid group reference {group}", repl, slash + 1)
            elif letter in "abfnrtv\\":
                text += "\a\b\f\n\r\t\v\\"["abfnrtv\\".index(letter)]
            elif letter.isascii() and letter.isalpha():
                raise PatternError(f"bad escape \\{letter}", repl, slash)
            else:
                text += "\\" + letter
            if group >= 0:
                parts.append((text, group))
                text = ""
        parts.append((text + repl[at:], -1))
        return parts

    def _named_group(self, repl: str, at: int) -> tuple[int, int]:
        if repl[at:at + 1] != "<":
            raise PatternError("missing <", repl, at)
        end = repl.find(">", at)
        name = repl[at + 1:] if end < 0 else repl[at + 1:end]
        if not name:
            raise PatternError("missing group name", repl, at + 1)
        if end < 0:
            raise PatternError("missing >, unterminated name", repl, at + 1)
        if name.isascii() and name.isdecimal():
            group = int(name)
        elif not name.isidentifier():
            raise PatternError(f"bad character in group name {name!r}", repl, at + 1)
        elif name in self.groupindex:
            group = self.groupindex[name]
        else:
            raise IndexError(f"unknown group name {name!r}")
        if group > self.groups:
            raise PatternError(f"invalid group reference {group}", repl, at + 1)
        return group, end + 1

    def __repr__(self) -> str:
        flags = _names(self.flags & ~32)
        return f"re.compile({repr(self.pattern)[:200]}{', ' if flags else ''}{flags})"

def _filled(template: list[tuple[str, int]], string: str, places: list[int]) -> str:
    parts: list[str] = []
    for text, group in template:
        parts.append(text)
        if group >= 0 and places[2 * group] >= 0:
            parts.append(PatternPart(string, places[2 * group], places[2 * group + 1]))
    return "".join(parts)

# What a pattern becomes that is written out in a program. The compiler calls `_written`.
class _Written:
    def __init__(self, pattern: str, flags: int, code: str, all_flags: int, names: str) -> None:
        self.pattern = pattern
        self.flags = flags
        self.code = code
        self.all_flags = all_flags
        self.names = names

def _written(pattern: str, flags: int, code: str, all_flags: int, names: str) -> _Written:
    return _Written(pattern, flags, code, all_flags, names)

_known: dict[tuple[str, int], Pattern] = {}

def _new(pattern: str, given: int, flags: int, names: str, code: list[int]) -> Pattern:
    groupindex = {name: number + 1 for number, name in enumerate(names.split(",")) if name}
    made = Pattern(pattern, flags, groupindex, code)
    if len(_known) >= 512:
        _known.clear()
    _known[pattern, given] = made
    return made

def compile(pattern: _Written, flags: int | _Flag = 0) -> Pattern:
    known = _known.get((pattern.pattern, pattern.flags))
    if known is not None:
        return known
    code: list[int] = []
    PatternUnpack(pattern.code, code)
    return _new(pattern.pattern, pattern.flags, pattern.all_flags, pattern.names, code)

def compile(pattern: str, flags: int | _Flag = 0) -> Pattern:
    given = flags.value if isinstance(flags, _Flag) else flags
    known = _known.get((pattern, given))
    if known is not None:
        return known
    code: list[int] = []
    answer = PatternRead(pattern, given, code)
    first, _, rest = answer.partition(",")
    if first == "-1":
        place, _, message = rest.partition(",")
        raise PatternError(message, pattern, int(place))
    if first == "-2":
        if rest.startswith(("cannot use", "ASCII")):
            raise ValueError(rest)
        raise PatternError(rest)
    if first == "-3":
        raise OverflowError("the repetition number is too large")
    return _new(pattern, given, int(first), rest, code)

def compile(pattern: Pattern, flags: int | _Flag = 0) -> Pattern:
    if (flags.value if isinstance(flags, _Flag) else flags) != 0:
        raise ValueError("cannot process flags argument with a compiled pattern")
    return pattern

def search[P: (_Written, str, Pattern)](pattern: P, string: str, flags: int | _Flag = 0) -> Match | None:
    return compile(pattern, flags).search(string)

def match[P: (_Written, str, Pattern)](pattern: P, string: str, flags: int | _Flag = 0) -> Match | None:
    return compile(pattern, flags).match(string)

def fullmatch[P: (_Written, str, Pattern)](pattern: P, string: str, flags: int | _Flag = 0) -> Match | None:
    return compile(pattern, flags).fullmatch(string)

def finditer[P: (_Written, str, Pattern)](pattern: P, string: str, flags: int | _Flag = 0) -> Iterator[Match]:
    return compile(pattern, flags).finditer(string)

def findall[P: (_Written, str, Pattern), T](pattern: P, string: str, flags: int | _Flag = 0) -> list[T]:
    return compile(pattern, flags).findall(string)

def split[P: (_Written, str, Pattern), T](pattern: P, string: str, maxsplit: int = 0, flags: int | _Flag = 0) -> list[T]:
    return compile(pattern, flags).split(string, maxsplit)

def sub[P: (_Written, str, Pattern)](pattern: P, repl: str, string: str, count: int = 0,
                                     flags: int | _Flag = 0) -> str:
    return compile(pattern, flags).sub(repl, string, count)

def sub[P: (_Written, str, Pattern)](pattern: P, repl: Callable[[Match], str], string: str, count: int = 0,
                                     flags: int | _Flag = 0) -> str:
    return compile(pattern, flags).sub(repl, string, count)

def subn[P: (_Written, str, Pattern)](pattern: P, repl: str, string: str, count: int = 0,
                                      flags: int | _Flag = 0) -> tuple[str, int]:
    return compile(pattern, flags).subn(repl, string, count)

def subn[P: (_Written, str, Pattern)](pattern: P, repl: Callable[[Match], str], string: str, count: int = 0,
                                      flags: int | _Flag = 0) -> tuple[str, int]:
    return compile(pattern, flags).subn(repl, string, count)

def escape(pattern: str) -> str:
    return "".join(["\\" + letter if letter in "()[]{}?*+-|^$\\.&~# \t\n\r\v\f" else letter for letter in pattern])

def purge() -> None:
    _known.clear()
