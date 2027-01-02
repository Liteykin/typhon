"""Lookups and insertions agree after collisions, gaps, resizes and switches to large integers."""

from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int


class Token:
    def __init__(self, value: int):
        self.value = value


def integers(limit: int) -> None:
    numbers: dict[int, int] = {}
    for i in range(limit):
        key = 17 + 64 * i
        numbers[key] = i
        assert numbers[key] == i
        assert key - 1 not in numbers
    for key in list(numbers)[::3]:
        del numbers[key]
    for i in range(limit):
        numbers[17 + 64 * i] = 3 * i
    print(len(numbers), sum(numbers.get(17 + 64 * i, -1) for i in range(limit + 1)))
    for i in range(limit * 3):
        key = (i * 197) % (limit + 1)
        numbers[key] = numbers.get(key, 0) + 1
    print(sum(numbers.get(i, 0) for i in range(limit + 1)))
    numbers[2**89] = 1
    numbers[-1] = -1
    print(numbers[2**89], -1 in numbers, numbers.get(17), sum(numbers.values()))


def objects(limit: int) -> None:
    keys = [Token(i % 3) for i in range(limit)]
    seen = set(keys)
    table = {key: key.value for key in keys}
    for key in keys[::2]:
        seen.remove(key)
        del table[key]
    print(sum(k in seen for k in keys), sum(table.get(k, -1) for k in keys))
    print(Token(1) in seen, Token(0) in table)
    for k in keys:
        table[k] = k.value
        seen.add(k)
    print(sum(table[k] for k in keys), len(seen))


def words(limit: int) -> None:
    keys = [str(i) + "\0" for i in range(limit)] + ["", "ab", "ab\0", "é", "12345678", "123456789", "🐍"]
    table = {word: i for i, word in enumerate(keys)}
    for word in keys[::3]:
        del table[word]
    print(sum(table.get(word, -1) for word in keys), len(table))
    for i, word in enumerate(keys):
        table[word] = i
    print(sum(table[word] for word in keys), len(table), "a" in table)
    table.clear()
    print("ab" in table, table.get("ab\0", -1))
    table.update({"ab\0": 7, "12345678": 8, "123456789": 9})
    print([table.get(key, -1) for key in ["ab", "ab\0", "12345678", "123456789"]])


def pairs(n: int) -> None:
    table = {Point(i - 2, -i): i for i in range(n)}
    print(sum(table.get(Point(i - 2, -i), -1) for i in range(n + 2)))
    for offset in [-1, -2, 2**61, 2**90]:
        table[Point(offset, 17)] = offset
    print([table[Point(i, 17)] for i in [-2, -1, 2**61, 2**90]], Point(17, -1) in table)


for limit in [0, 1, 6, 32, 513]:
    integers(limit)
    objects(limit)
    words(limit)
    pairs(limit)
