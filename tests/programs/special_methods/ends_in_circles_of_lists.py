"""Lists that only have themselves go away while the program runs, also if it makes nothing but lists."""

from collections.abc import Callable


class Part:
    ended = 0

    def __del__(self) -> None:
        Part.ended += 1


def displayed(part: Part) -> list[object]:
    return [part, 1]


def spread(part: Part) -> list[object]:
    return [*one(part), 1]


def one(part: Part) -> tuple[object]:
    return (part,)


def repeated(part: Part) -> list[object]:
    return [part] * 2


def comprehended(part: Part) -> list[object]:
    return [part for _ in range(2)]


def filtered(part: Part) -> list[object]:
    return [part for number in range(3) if number != 1]


def copied(part: Part) -> list[object]:
    return list(one(part))


def ends_on_the_way(make: Callable[[Part], list[object]]) -> bool:
    parts = [Part() for _ in range(25000)]
    before = Part.ended
    while parts:
        circle = make(parts.pop())
        circle.append(circle)
    return Part.ended > before


for make in (displayed, spread, repeated, comprehended, filtered, copied):
    print(ends_on_the_way(make))
