"""What a method of a class below changes, is seen after a search and while a list is sorted."""

import sys

count = 0


class C:
    def __init__(self, x: int) -> None:
        self.x = x


class D(C):
    def __hash__(self) -> int:
        global count
        count += 1
        return self.x

    def __eq__(self, other: object) -> bool:
        global count
        count += 10
        return isinstance(other, C) and other.x == self.x


def look(d: dict[C, int], x: C) -> int:
    before = count
    is_there = x in d
    return count - before + (1000 if is_there else 0)


def index(xs: list[C], x: C) -> int:
    before = count
    place = xs.index(x)
    return count - before + 1000 * place


n = len(sys.argv)
print(look({D(1): 1}, D(n)), look({C(1): 1}, C(n)), index([D(3), D(1)], D(n)))


class Item:
    def __init__(self, n: int) -> None:
        self.n = n


class Watched(Item):
    def __lt__(self, other: Item) -> bool:
        seen.append(len(items))
        return self.n < other.n


seen: list[int] = []
items: list[Item] = [Watched(3), Watched(n), Watched(2)]


def order(all: list[Watched]) -> None:
    all.sort()


class Low:
    def __init__(self, n: int) -> None:
        self.n = n

    def __lt__(self, other: "Low") -> bool:
        return self.n < other.n


class Lower(Low):
    def __lt__(self, other: Low) -> bool:
        seen.append(len(lows))
        return self.n < other.n


lows: list[Low] = [Lower(3), Lower(n), Lower(2)]
lows.sort()
print(seen, [low.n for low in lows])
