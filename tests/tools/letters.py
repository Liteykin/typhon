"""Writes `letters.bin` and `names.bin` in `crates/runtime/src/unicode/`: what the module
`unicodedata` of Python 3.15 knows about each letter, and the names of the letters.

    python3 tests/tools/letters.py

Both files are lists of numbers with 32 bits. The first ones say where each section starts. Most
sections are ranges of letters with the same value: `start << 11 | value`, up to the next one.
"""

import ctypes
import unicodedata
from collections import Counter
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

FOLDER = Path(__file__).resolve().parent.parent.parent / "crates" / "runtime" / "src" / "unicode"
OLD = unicodedata.ucd_3_2_0
CODES = range(0x110000)

CATEGORIES = "Lu Ll Lt Mn Mc Me Nd Nl No Zs Zl Zp Cc Cf Cs Co Cn Lm Lo Pc Pd Ps Pe Pi Pf Po Sm Sc Sk So".split()
DIRECTIONS = "- L LRE LRO R AL RLE RLO PDF EN ES ET AN CS NSM BN B S WS ON LRI RLI FSI PDI".split()
WIDTHS = "F H W Na A N".split()
BREAKS = "Other Prepend CR LF Control Extend Regional_Indicator SpacingMark L V T LV LVT ZWJ".split()
CONJUNCTS = "None Linker Consonant Extend".split()
TAGS = "- <noBreak> <compat> <super> <fraction> <medial> <initial> <isolated> <final> <font> <sub> <circle> <square> " \
    "<vertical> <wide> <narrow> <small>".split()


def ranges(value: Callable[[str], int]) -> list[int]:
    out, last = [], -1
    for code in CODES:
        found = value(chr(code))
        if found != last:
            out.append(code << 11 | found)
            last = found
    return out


def number_ranges(data: object, sections: list[list[int]]) -> None:
    """Ranges of letters whose numbers go up by one. A value is the place of a number, plus one. Each
    number has the digits of the one above the line, its zeros, the one below, and which of the
    functions `decimal` and `digit` know it."""
    starts, numbers = [], []
    last: tuple[int, int, int, int] | None = None
    for code in CODES:
        letter = chr(code)
        value = data.numeric(letter, None)
        if value is None:
            if last is not None:
                starts.append(code << 11)
            last = None
            continue
        part = Fraction(value).limit_denominator(1000)
        above, zeros = part.numerator, 0
        while above >= 1 << 20:
            assert above % 10 == 0
            above, zeros = above // 10, zeros + 1
        kind = (data.decimal(letter, None) is not None) * 2 + (data.digit(letter, None) is not None)
        if data.digit(letter, None) is not None:
            assert data.digit(letter) == value and (kind < 2 or data.decimal(letter) == value)
        new = (above, zeros, part.denominator, kind)
        if last is None or new != (last[0] + 1, *last[1:]) or zeros or part.denominator > 1:
            numbers += [above & 0xFFFFFFFF, zeros, part.denominator, kind]
            starts.append(code << 11 | len(numbers) // 4)
        last = new
    sections += [starts, numbers]


def write(name: str, sections: list[list[int] | bytes]) -> None:
    out, start = b"", len(sections)
    places = []
    for section in sections:
        data = section if isinstance(section, bytes) else b"".join(n.to_bytes(4, "little") for n in section)
        data += bytes(-len(data) % 4)
        places.append(start)
        start += len(data) // 4
        out += data
    (FOLDER / name).write_bytes(b"".join(n.to_bytes(4, "little") for n in places) + out)
    print(name, len(out), [len(section) for section in sections])


def letters() -> None:
    blocks = list(dict.fromkeys(unicodedata.block(chr(code)) for code in CODES))
    sections: list[list[int] | bytes] = []
    for data in (unicodedata, OLD):
        def flags(letter: str) -> int:
            if data is OLD:
                return data.mirrored(letter)
            others = (unicodedata.extended_pictographic, unicodedata.isxidstart, unicodedata.isxidcontinue)
            return data.mirrored(letter) + sum(other(letter) << place for place, other in enumerate(others, 1))

        sections += [
            ranges(lambda letter: CATEGORIES.index(data.category(letter))),
            ranges(lambda letter: DIRECTIONS.index(data.bidirectional(letter) or "-")),
            ranges(lambda letter: WIDTHS.index(data.east_asian_width(letter))),
            ranges(flags),
        ]
        number_ranges(data, sections)
    sections += [
        ranges(unicodedata.combining),
        ranges(lambda letter: BREAKS.index(unicodedata.grapheme_cluster_break(letter))),
        ranges(lambda letter: CONJUNCTS.index(unicodedata.indic_conjunct_break(letter))),
        ranges(lambda letter: blocks.index(unicodedata.block(letter))),
        "\n".join(blocks).encode() + b"\n",
    ]

    # What a letter is made of: its number, the tag and the count of its parts, and where they are.
    entries, parts, pairs = [], [], []
    for code in CODES:
        found = unicodedata.decomposition(chr(code)).split()
        if not found or 0xAC00 <= code < 0xD7A4:
            continue
        tag = TAGS.index(found.pop(0)) if found[0].startswith("<") else 0
        made_of = [int(part, 16) for part in found]
        entries += [code << 11 | tag << 5 | len(made_of), len(parts)]
        parts += made_of
        if tag == 0 and len(made_of) == 2 and unicodedata.normalize("NFC", chr(code)) == chr(code):
            pairs.append([*made_of, code])
    sections += [entries, parts, [number for pair in sorted(pairs) for number in pair]]

    # The few letters that version 3.2 takes apart in another way.
    changed = []
    for code in CODES:
        old = OLD.normalize("NFD", chr(code))
        if OLD.category(chr(code)) != "Cn" and old != unicodedata.normalize("NFD", chr(code)):
            assert len(old) == 1
            changed += [code, ord(old)]
    sections.append(changed)
    write("letters.bin", sections)


class Names(ctypes.Structure):
    """What the module offers to the parser, which also knows other names of letters."""

    _fields_ = [("name", ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_uint32, ctypes.c_char_p, ctypes.c_int, ctypes.c_int))]


def other_names() -> dict[str, str]:
    pointer = ctypes.pythonapi.PyCapsule_GetPointer
    pointer.restype, pointer.argtypes = ctypes.c_void_p, [ctypes.py_object, ctypes.c_char_p]
    api = pointer(unicodedata._ucnhash_CAPI, b"unicodedata._ucnhash_CAPI")
    names = ctypes.cast(api, ctypes.POINTER(Names)).contents
    text = ctypes.create_string_buffer(512)
    found = [text.value.decode() for code in range(0xF0000, 0xF1000) if names.name(code, text, 512, 1)]
    return {name: unicodedata.lookup(name) for name in found}


def short(value: int) -> bytes:
    """One byte for the most common words, and two for all others."""
    return bytes([value]) if value < 128 else bytes([128 + (value - 128 >> 8), value - 128 & 255])


def names() -> None:
    known = {code: unicodedata.name(chr(code), "") for code in CODES}
    # Many names only have the number of the letter at their end.
    numbered: list[list[int]] = []
    prefixes: list[str] = []
    others: list[tuple[int, str]] = []
    for code, name in known.items():
        prefix = name.removesuffix(f"{code:X}")
        if 0xAC00 <= code < 0xD7A4 or not name:
            continue
        if prefix == name:
            others.append((code, name))
            continue
        if prefix not in prefixes:
            prefixes.append(prefix)
        place = prefixes.index(prefix)
        if numbered and numbered[-1][1] == code - 1 and numbered[-1][2] == place:
            numbered[-1][1] = code
        else:
            numbered.append([code, code, place])
    more = other_names()
    counts = Counter(word for name in [*(name for _, name in others), *more] for word in name.split(" "))
    words = [word for word, _ in counts.most_common()]
    place_of = {word: place for place, word in enumerate(words)}
    assert len(words) < 128 + 128 * 256

    def packed(name: str) -> bytes:
        return b"".join(short(place_of[word]) for word in name.split(" "))

    # Each name has its length first. There is a place for every 32nd one.
    text, places, codes = b"", [], []
    for index, (code, name) in enumerate(others):
        if index % 32 == 0:
            places += [code, len(text)]
        codes.append(code)
        data = packed(name)
        gap = code - codes[-2] if index % 32 else 0
        assert len(data) < 32
        # The distance to the letter before it is nearly always 1.
        text += bytes([len(data) << 3 | min(gap, 7)]) + (gap.to_bytes(3, "little") if gap >= 7 else b"") + data
    word_text, word_places = b"", []
    for index, word in enumerate(words):
        if index % 32 == 0:
            word_places.append(len(word_text))
        word_text += word.encode() + b" "
    rest = "\n".join(f"{name}={letters}" for name, letters in more.items() if letters != "\n").encode()
    lines = [name for name, letters in more.items() if letters == "\n"]
    sections: list[list[int] | bytes] = [
        [number for run in numbered for number in run], "\n".join(prefixes).encode() + b"\n",
        word_places, word_text, places, text, rest + b"\n", ("\n".join(lines) + "\n").encode(),
    ]
    write("names.bin", [sections[0], sections[1], sections[2], sections[3], sections[4], sections[5], sections[6],
                        sections[7]])


letters()
names()
