"""`isinstance` and `match` with a generic class of which there are several kinds."""

from typing import Any


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def size(self) -> int:
        return len(str(self.item))

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Box) and str(self.item) == str(other.item)


class Pair[T](Box[T]):
    def second(self) -> T:
        return self.item


def tell(x: object) -> str:
    if isinstance(x, Box):
        return f"box {x.item} {x.size()}"
    return "no box"


def kind(x: int | Box[int] | Box[str]) -> int:
    if not isinstance(x, Box):
        return x + 1
    return x.size()


def match_it(x: Any) -> str:
    match x:
        case Pair():
            return f"pair {x.second()}"
        case Box(item=1):
            return "one"
        case Box():
            return f"box {x.item}"
        case _:
            return "?"


for x in [Box(1), Box("abc"), 5, Pair(2.5), Pair("s"), None]:
    print(tell(x), match_it(x), isinstance(x, (Box, int)), isinstance(x, Pair))
print(kind(3), kind(Box(12)), kind(Box("abc")))
print(Box(1) == Box(1), Box(1) == Box(2))


def is_box(x: object) -> bool:
    return isinstance(x, Box)


print(is_box(Box(1)), is_box(2), is_box(Box("a")))
