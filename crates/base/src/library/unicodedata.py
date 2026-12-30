# What Unicode knows about letters.
import sys
from builtins.values import slice
from typing import Iterator

def LetterProperty(code: int, section: int) -> int: ...
def LetterNumber(code: int, is_old: int, kind: int) -> float: ...
def LetterBlock(code: int) -> str: ...
def LetterParts(code: int) -> str: ...
def LetterName(code: int) -> str: ...
def LetterCalled(name: str) -> str: ...
def LettersNormal(text: str, form: int) -> str: ...
def LettersTogether(text: str) -> str: ...

unidata_version = "17.0.0"

_CATEGORIES = "Lu Ll Lt Mn Mc Me Nd Nl No Zs Zl Zp Cc Cf Cs Co Cn Lm Lo Pc Pd Ps Pe Pi Pf Po Sm Sc Sk So".split()
_DIRECTIONS = " L LRE LRO R AL RLE RLO PDF EN ES ET AN CS NSM BN B S WS ON LRI RLI FSI PDI".split(" ")
_WIDTHS = "F H W Na A N".split()
_BREAKS = "Other Prepend CR LF Control Extend Regional_Indicator SpacingMark L V T LV LVT ZWJ".split()
_CONJUNCTS = "None Linker Consonant Extend".split()
_FORMS = {"NFC": 0, "NFD": 1, "NFKC": 2, "NFKD": 3}
_UNASSIGNED = 16

def _code(letter: str, function: str, place: str = "") -> int:
    if len(letter) != 1:
        raise TypeError(
            f"{function}(): argument {place}must be a unicode character, not a string of length {len(letter)}"
        )
    return ord(letter)

def _number(chr: str, function: str, is_old: int, kind: int) -> float:
    return LetterNumber(_code(chr, function, "1 "), is_old, kind)

def _normal(form: str, text: str, is_old: int) -> str:
    if form not in _FORMS:
        raise ValueError("invalid normalization form")
    return LettersNormal(text, _FORMS[form] + is_old * 4)

def category(chr: str, /) -> str:
    return _CATEGORIES[LetterProperty(_code(chr, "category"), 0)]

def bidirectional(chr: str, /) -> str:
    return _DIRECTIONS[LetterProperty(_code(chr, "bidirectional"), 1)]

def east_asian_width(chr: str, /) -> str:
    return _WIDTHS[LetterProperty(_code(chr, "east_asian_width"), 2)]

def combining(chr: str, /) -> int:
    return LetterProperty(_code(chr, "combining"), 12)

def mirrored(chr: str, /) -> int:
    return LetterProperty(_code(chr, "mirrored"), 3) & 1

def extended_pictographic(chr: str, /) -> bool:
    return LetterProperty(_code(chr, "extended_pictographic"), 3) & 2 != 0

def isxidstart(chr: str, /) -> bool:
    return LetterProperty(_code(chr, "isxidstart"), 3) & 4 != 0

def isxidcontinue(chr: str, /) -> bool:
    return LetterProperty(_code(chr, "isxidcontinue"), 3) & 8 != 0

def grapheme_cluster_break(chr: str, /) -> str:
    return _BREAKS[LetterProperty(_code(chr, "grapheme_cluster_break"), 13)]

def indic_conjunct_break(chr: str, /) -> str:
    return _CONJUNCTS[LetterProperty(_code(chr, "indic_conjunct_break"), 14)]

def block(chr: str, /) -> str:
    return LetterBlock(_code(chr, "block"))

def decomposition(chr: str, /) -> str:
    return LetterParts(_code(chr, "decomposition"))

def decimal(chr: str, /) -> int:
    value = _number(chr, "decimal", 0, 2)
    if value != value:
        raise ValueError("not a decimal")
    return int(value)

def decimal[T](chr: str, default: T, /) -> int | T:
    value = _number(chr, "decimal", 0, 2)
    return default if value != value else int(value)

def digit(chr: str, /) -> int:
    value = _number(chr, "digit", 0, 1)
    if value != value:
        raise ValueError("not a digit")
    return int(value)

def digit[T](chr: str, default: T, /) -> int | T:
    value = _number(chr, "digit", 0, 1)
    return default if value != value else int(value)

def numeric(chr: str, /) -> float:
    value = _number(chr, "numeric", 0, 0)
    if value != value:
        raise ValueError("not a numeric character")
    return value

def numeric[T](chr: str, default: T, /) -> float | T:
    value = _number(chr, "numeric", 0, 0)
    return default if value != value else value

def name(chr: str, /) -> str:
    found = LetterName(_code(chr, "name", "1 "))
    if not found:
        raise ValueError("no such name")
    return found

def name[T](chr: str, default: T, /) -> str | T:
    return LetterName(_code(chr, "name", "1 ")) or default

def lookup(name: str, /) -> str:
    if len(name) > 256:
        raise KeyError("name too long")
    found = LetterCalled(name)
    if not found:
        raise KeyError(f"undefined character name '{name}'")
    return found

def normalize(form: str, unistr: str, /) -> str:
    return _normal(form, unistr, 0)

def is_normalized(form: str, unistr: str, /) -> bool:
    return _normal(form, unistr, 0) == unistr

# A part of a text that a person sees as one letter.
class _Segment:

    def __init__(self, text: str, start: int, end: int) -> None:
        self._text = text
        self.start = start
        self.end = end

    def __repr__(self) -> str:
        return f"<Segment {self.start}:{self.end}>"

    def __str__(self) -> str:
        return self._text

def iter_graphemes(unistr: str, start: int = 0, end: int = sys.maxsize, /) -> Iterator[_Segment]:
    first, last, _ = slice(start, end).indices(len(unistr))
    whole = unistr[first:last]
    before = 0
    for place in LettersTogether(whole).split():
        yield _Segment(whole[before:int(place)], first + before, first + int(place))
        before = int(place)

# An older version of Unicode, which the names of the internet need.
class UCD:
    __module__ = "unicodedata"

    def __init__(self) -> None:
        self.unidata_version = "3.2.0"

    def __repr__(self) -> str:
        return f"<unicodedata.UCD object at {id(self):#x}>"

    def _is_new(self, code: int) -> bool:
        return LetterProperty(code, 6) == _UNASSIGNED

    def category(self, chr: str, /) -> str:
        return _CATEGORIES[LetterProperty(_code(chr, "category"), 6)]

    def bidirectional(self, chr: str, /) -> str:
        return _DIRECTIONS[LetterProperty(_code(chr, "bidirectional"), 7)]

    def east_asian_width(self, chr: str, /) -> str:
        return _WIDTHS[LetterProperty(_code(chr, "east_asian_width"), 8)]

    def combining(self, chr: str, /) -> int:
        code = _code(chr, "combining")
        return 0 if self._is_new(code) else LetterProperty(code, 12)

    def mirrored(self, chr: str, /) -> int:
        return LetterProperty(_code(chr, "mirrored"), 9)

    def decomposition(self, chr: str, /) -> str:
        code = _code(chr, "decomposition")
        return "" if self._is_new(code) else LetterParts(code)

    def decimal(self, chr: str, /) -> int:
        value = _number(chr, "decimal", 1, 2)
        if value != value:
            raise ValueError("not a decimal")
        return int(value)

    def decimal[T](self, chr: str, default: T, /) -> int | T:
        value = _number(chr, "decimal", 1, 2)
        return default if value != value else int(value)

    # CPython takes these from the new version.
    def digit(self, chr: str, /) -> int:
        return digit(chr)

    def digit[T](self, chr: str, default: T, /) -> int | T:
        return digit(chr, default)

    def numeric(self, chr: str, /) -> float:
        value = _number(chr, "numeric", 1, 0)
        if value != value:
            raise ValueError("not a numeric character")
        return value

    def numeric[T](self, chr: str, default: T, /) -> float | T:
        value = _number(chr, "numeric", 1, 0)
        return default if value != value else value

    def name(self, chr: str, /) -> str:
        code = _code(chr, "name", "1 ")
        found = "" if self._is_new(code) else LetterName(code)
        if not found:
            raise ValueError("no such name")
        return found

    def name[T](self, chr: str, default: T, /) -> str | T:
        code = _code(chr, "name", "1 ")
        return ("" if self._is_new(code) else LetterName(code)) or default

    def lookup(self, name: str, /) -> str:
        return lookup(name)

    def normalize(self, form: str, unistr: str, /) -> str:
        return _normal(form, unistr, 1)

    def is_normalized(self, form: str, unistr: str, /) -> bool:
        return _normal(form, unistr, 1) == unistr

def UCD(*, _is_made: bool) -> UCD:
    return UCD()

def UCD() -> UCD:
    raise TypeError("cannot create 'unicodedata.UCD' instances")

ucd_3_2_0: UCD = UCD(_is_made=True)
