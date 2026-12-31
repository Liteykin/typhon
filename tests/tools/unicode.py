"""Writes `crates/runtime/src/unicode/tables.rs`: what Python 3.15 knows about letters.

    python3 tests/tools/unicode.py
"""

import unicodedata
from collections.abc import Callable
from pathlib import Path

LETTERS = [chr(code) for code in range(0x110000) if not 0xD800 <= code < 0xE000]
# All letters before this one have one or two bytes in UTF-8.
TWO_BYTES = 0x800
# What a large sigma becomes, and what it becomes at the end of a word.
SIGMAS = "\u03c3\u03c2"


def once(items: list[bytes], size: int) -> tuple[bytes, bytes]:
    """The items without those that are there twice, and the index that each of them has there. They
    have `size` bytes each, and the first one is all zeros."""
    places = {bytes(size): 0}
    index = [places.setdefault(item, len(places)) for item in items]
    return b"".join(places), bytes(index)


def table(data: bytes, near: int) -> str:
    """A byte for each place: the first ones, and then blocks of 16 in groups of 16 blocks. After the
    last group, all of them are 0."""
    first, data = data[:near], (bytes(near) + data[near:]).rstrip(b"\0")
    data += bytes(-len(data) % 256)
    blocks, places = once([data[at : at + 16] for at in range(0, len(data), 16)], 16)
    groups, order = once([places[at : at + 16] for at in range(0, len(places), 16)], 16)
    groups, blocks = f"{quoted(groups)}.as_chunks().0", f"{quoted(blocks)}.as_chunks().0"
    return f"Table {{ first: {quoted(first)}, order: {quoted(order)}, groups: {groups}, blocks: {blocks} }}"


def letters_with(test: Callable[[str], bool]) -> str:
    """A bit for each letter that says whether it has a property."""
    data = bytearray(0x110000 // 8)
    for letter in LETTERS:
        data[ord(letter) // 8] |= test(letter) << ord(letter) % 8
    return f"Letters({table(bytes(data), TWO_BYTES // 8)})"


def changes(new: Callable[[str], str]) -> str:
    """The number of a change for each letter. What a letter becomes is the sum of its code and what
    the change adds, or up to three letters. Those come after all others."""
    adds = {letter: ord(new(letter)) - ord(letter) for letter in LETTERS if len(new(letter)) == 1}
    several = {letter: new(letter) for letter in LETTERS if len(new(letter)) > 1}
    every = [*dict.fromkeys([0, *adds.values()]), *dict.fromkeys(several.values())]
    numbers = {change: number for number, change in enumerate(every)}
    data = bytearray(0x110000)
    for letter, change in {**adds, **several}.items():
        data[ord(letter)] = numbers[change]
    rows = [[ord(c) for c in change.ljust(3, "\0")] for change in every if isinstance(change, str)]
    sums = [change for change in every if isinstance(change, int)]
    ascii = f"[{new('A') != 'A'}, {new('a') != 'a'}]".lower()
    sigma = "Some(ends_word)" if len(new("\u03a3")) > 1 else "None"
    letters = f"table: {table(bytes(data), TWO_BYTES)}, adds: &{sums}, several: &{rows}"
    return f"Changes {{ {letters}, ascii: {ascii}, sigma: {sigma} }}"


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
CHANGES: dict[str, Callable[[str], str]] = {
    "TO_UPPER": str.upper,
    "TO_LOWER": lambda c: SIGMAS if c == "\u03a3" else c.lower(),
    "TO_TITLE": str.title,
    "TO_FOLD": str.casefold,
    "TO_SWAPPED": lambda c: SIGMAS if c == "\u03a3" else c.swapcase(),
}

lines = [
    f"//! What Unicode {unicodedata.unidata_version} says about letters, as Python 3.15 knows it.",
    "//! Written by `tests/tools/unicode.py`.",
    "",
    "use super::{Changes, Letters, Table, ends_word};",
    "",
]
for name, test in PROPERTIES.items():
    lines += ["#[rustfmt::skip]", f"pub static {name}: Letters = {letters_with(test)};"]
for name, new in CHANGES.items():
    lines += ["#[rustfmt::skip]", f"pub static {name}: Changes = {changes(new)};"]

folder = Path(__file__).resolve().parent.parent.parent / "crates" / "runtime" / "src" / "unicode"
folder.mkdir(exist_ok=True)
(folder / "tables.rs").write_text("\n".join(lines) + "\n")
