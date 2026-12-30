"""Built-in functions with every argument that they have, by place and by name."""

import sys


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return f"Point({self.x})"


def size(value: str) -> int:
    return len(value)


words = ["ccc", "a", "bb"]
print(max(words, key=size), min(words, key=len), max("a", "bbb", "cc", key=size), min("bb", "a", key=len))
print(max(words, default="none"), min([], default=5), max(3, 1.5))
print(sorted(words, key=size, reverse=True), sorted((3, 1)), sorted("cab"), sorted({"b": 1, "a": 2}))
print(sum([1, 2], 10), sum([1.5], start=1.5), sum((x * 2 for x in [1, 2]), start=5))
print(int("ff", 16), int("0b11", base=0), int(2.9), int(True), int(" 7 "), int("-1_000"))
print(round(2.567, 2), round(2.5), round(2.5, ndigits=0), pow(2, 10), pow(2, 10, 1000), pow(2, -1))
print(*words, sep="-", end="!\n", file=sys.stdout, flush=True)
print(*[1, 2], *(3, 4), "end", sep=", ")
print(list(enumerate(words, start=1)), list(zip(words, [1, 2, 3], strict=True)), list(reversed(words)))
print(abs(-2.5), divmod(-7, 2), bin(5), oct(8), hex(255), chr(97), ord("a"), hash(5), bool([]))
print(isinstance(Point(1), Point), callable(size), repr(Point(2)), ascii("ä"), format(5, "03d"), str(b"ab", "utf-8"))
print(all(x > 0 for x in [1, 2]), any([]), len(range(0, 10, 3)), list(filter(None, [0, 1, 2])), list(map(size, words)))
