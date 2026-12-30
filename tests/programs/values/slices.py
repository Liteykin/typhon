"""A `slice` in variables and between the brackets of own classes."""

import sys
from collections.abc import Sequence
from typing import overload

n = len(sys.argv) + 4
xs = [i * 10 for i in range(n)]


class Words:
    def __init__(self, words: list[str]) -> None:
        self.words = words

    def __getitem__(self, key: int | slice) -> str:
        if isinstance(key, slice):
            return " ".join(self.words[key])
        return self.words[key]


class Row:
    def __init__(self, items: list[int]) -> None:
        self.items = items

    @overload
    def __getitem__(self, key: int) -> int: ...
    @overload
    def __getitem__(self, key: slice) -> "Row": ...

    def __getitem__(self, key: int | slice) -> "int | Row":
        if isinstance(key, slice):
            return Row([self.items[i] for i in range(*key.indices(len(self.items)))])
        return self.items[key]

    def __setitem__(self, key: int | slice, value: int) -> None:
        if isinstance(key, slice):
            for i in range(*key.indices(len(self.items))):
                self.items[i] = value
        else:
            self.items[key] = value

    def __delitem__(self, key: slice) -> None:
        del self.items[key]

    def __repr__(self) -> str:
        return f"Row({self.items})"


def cut(items: Sequence[int], by: slice) -> list[int]:
    return list(items[by])


def cut_text(text: str, by: slice | None = None) -> str:
    return text if by is None else text[by]


s = slice(1, None, 2)
print(s, s.start, s.stop, s.step, slice(5), slice(1, n), slice(None), type(s), type(s).__name__)
print(xs[s], "abcdef"[s], (1, 2, 3, 4)[s], b"abcdef"[s], bytearray(b"abcd")[s], range(n)[s])
print(xs[slice(2)], xs[slice(None, None, -1)], xs[slice(-2, None)], xs[slice(1, n - 1)])
print(slice(1, None).indices(5), slice(None, None, -1).indices(n), slice(-100, 100, 3).indices(7))
print(slice(5, 1, -2).indices(3), slice(-3, -1).indices(10), slice(-1, -100, -1).indices(n))
print(s == slice(1, None, 2), s != slice(1, 2), slice(1, 2) == slice(1, 2, 1), hash(slice(1, 2, 3)))

print(slice(1, 2) < slice(1, 3), slice(1, 2) >= slice(1, 3), max(slice(3, n), slice(3, 4), slice(2, 9)))

words = Words("a b c d e f".split())
print(words[1], words[1:3], words[::2], words[-1], words[n:], words[:], words[s])
row = Row(xs[:])
print(row[1] + 1, row[1:], row[1:][0] + 2, row[::-1])
row[1:3] = 7
row[0] = 5
print(row)
del row[1:3]
print(row)

items = xs[:]
items[slice(1, 3)] = [1, 2, 3, 4]
print(items)
del items[s]
print(items)
items[:1] = (7, 8, 9)
print(items)
data = bytearray(b"abcdef")
data[slice(1, 3)] = b"xyz"
print(data)

parts = {"head": slice(0, 2), "tail": slice(2, None)}
print({name: xs[part] for name, part in parts.items()}, parts)
print(cut(xs, slice(1, 3)), cut((1, 2, 3), slice(1)), cut(range(9), slice(2, 8, 3)))
print(cut_text("hello", slice(1, 3)), cut_text("a"))

try:
    print(slice(1, 2, n - n).indices(3))
except ValueError as e:
    print(e)
try:
    print(slice(1, 2).indices(-n))
except ValueError as e:
    print(e)
try:
    print(xs[slice(1, 2, n - n)])
except ValueError as e:
    print(e)
