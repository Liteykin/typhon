"""Writes `crates/runtime/src/unicode/tables.rs`: what Python 3.15 knows about letters.

    python3 tests/tools/unicode.py
"""

import unicodedata
from collections.abc import Callable
from pathlib import Path

LETTERS = [chr(code) for code in range(0x110000) if not 0xD800 <= code < 0xE000]


def number(value: int) -> bytes:
    """A number with seven bits in each byte. The highest bit says that more bytes follow."""
    out = bytearray()
    while value >= 128:
        out.append(value & 127 | 128)
        value >>= 7
    return bytes([*out, value])


def signed(value: int) -> bytes:
    return number(value * 2 if value >= 0 else -value * 2 - 1)


def runs(test: Callable[[str], bool]) -> bytes:
    """The lengths of the ranges of letters without and with a property, in turns."""
    out, start, last = b"", 0, False
    for letter in LETTERS:
        if test(letter) != last:
            out += number(ord(letter) - start)
            start, last = ord(letter), not last
    return out


def changes(new: Callable[[str], str], known: Callable[[str], str]) -> tuple[bytes, str]:
    """The letters that become another one, as ranges: the distance to the next range, its length,
    the step between its letters, and what is added to each. Then those that become several."""
    pairs = [(letter, new(letter)) for letter in LETTERS if new(letter) != known(letter)]
    single = {ord(letter): ord(to) - ord(letter) for letter, to in pairs if len(to) == 1}
    out, end = b"", 0
    while single:
        start = min(single)
        add = single[start]
        lengths = {}
        for step in (1, 2):
            count = 1
            while single.get(start + count * step) == add:
                count += 1
            lengths[step] = count
        step = 1 if lengths[1] >= lengths[2] else 2
        for index in range(lengths[step]):
            del single[start + index * step]
        out += signed(start - end) + number(lengths[step]) + number(step) + signed(add)
        end = start + (lengths[step] - 1) * step
    return out, " ".join(letter + to for letter, to in pairs if len(to) != 1)


def is_final(text: str) -> bool:
    """Whether an uppercase sigma after this text gets the form for the end of a word."""
    return (text + "\u03a3").lower().endswith("\u03c2")


def quoted(data: bytes) -> str:
    return 'b"' + "".join(f"\\x{byte:02x}" for byte in data) + '"'


PROPERTIES: dict[str, Callable[[str], bool]] = {
    "ALPHA": str.isalpha,
    "DECIMAL": str.isdecimal,
    "DIGIT": str.isdigit,
    "NUMERIC": str.isnumeric,
    "LOWER": str.islower,
    "UPPER": str.isupper,
    "TITLE": lambda c: unicodedata.category(c) == "Lt",
    "CASED": lambda c: (c + "a").title().endswith("a"),
    "IGNORED": lambda c: is_final("A" + c) and not is_final("1" + c),
    "STARTS_NAME": str.isidentifier,
    "IN_NAME": lambda c: ("a" + c).isidentifier(),
    "PRINTABLE": str.isprintable,
}
CHANGES = {
    "TO_UPPER": changes(str.upper, str),
    "TO_LOWER": changes(str.lower, str),
    "TO_TITLE": changes(str.title, str.upper),
    "TO_FOLD": changes(str.casefold, str.lower),
}

lines = [
    f"//! What Unicode {unicodedata.unidata_version} says about letters, as Python 3.15 knows it.",
    "//! Written by `tests/tools/unicode.py`.",
    "",
    "use super::Changes;",
    "",
]
for name, test in PROPERTIES.items():
    lines += ["#[rustfmt::skip]", f"pub static {name}: &[u8] = {quoted(runs(test))};"]
for name, (ranges, several) in CHANGES.items():
    text = "".join(c if c == " " else f"\\u{{{ord(c):x}}}" for c in several)
    changed = f'Changes {{ ranges: {quoted(ranges)}, several: "{text}" }}'
    lines += ["#[rustfmt::skip]", f"pub static {name}: Changes = {changed};"]

folder = Path(__file__).resolve().parent.parent.parent / "crates" / "runtime" / "src" / "unicode"
folder.mkdir(exist_ok=True)
(folder / "tables.rs").write_text("\n".join(lines) + "\n")
for name, test in PROPERTIES.items():
    print(name, len(runs(test)))
for name, (ranges, several) in CHANGES.items():
    print(name, len(ranges), len(several.encode()))
