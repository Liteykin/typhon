"""An item that is `None` stays `None` in every place that also takes something else."""

from collections.abc import Generator, Iterator


class Twice:
    def __init__(self) -> None:
        self.left = 2

    def __iter__(self) -> "Twice":
        return self

    def __next__(self) -> None:
        if self.left == 0:
            raise StopIteration
        self.left -= 1


class Place:
    def __init__(self) -> None:
        self.number: int | None = 1


def nothing(number: int) -> None:
    pass


def once() -> Iterator[None]:
    yield None


def twice() -> Generator[None, None, int]:
    yield from Twice()
    return 7


def show(number: int | None, size: float | None, flag: bool | None, either: int | str | None, any: object) -> str:
    return f"{number} {size} {flag} {either} {any}"


def first() -> int | None:
    for item in once():
        return item
    return 3


def last() -> int | None:
    result: int | None = 5
    for item in Twice():
        result = item
    return result


def chosen(is_first: bool) -> int | None:
    for item in once():
        return item if is_first else 4
    return 3


def one_by_one() -> Iterator[int | None]:
    yield 1
    for item in once():
        yield item


def from_others() -> Iterator[int | None]:
    yield from once()
    yield from Twice()
    yield 2


def with_result() -> Iterator[int | None]:
    result = yield from twice()
    yield result


def captured() -> list[int | None]:
    found: list[int | None] = []
    for item in once():

        def add() -> None:
            found.append(item)

        add()
    return found


for item in map(nothing, [1, 2]):
    print(show(item, item, item, item, item))
for item in (nothing(number) for number in range(1)):
    print(show(item, item, item, item, item))
print(first(), last(), chosen(True), chosen(False))
print(list(one_by_one()), list(from_others()), list(with_result()), captured())

kept = with_result()
print(next(kept), next(kept), next(kept), next(kept, 8))
others = from_others()
print(next(others), next(others), next(others), next(others))

place, numbers = Place(), [1, None]
names: dict[str, int | None] = {}
for item in Twice():
    place.number = item
    numbers.append(item)
    names["last"] = item
    again: int | None = item
    print(again)
print(place.number, numbers, names)

first_one: int | None
second: int | None
first_one, second = Twice()
print(first_one, second, show(first_one, None, None, second, first_one))
both: list[int | None] = [1, 2]
both[0], both[1] = Twice()
print(both)
try:
    both[0], both[1], first_one = Twice()
except ValueError as error:
    print(error)
