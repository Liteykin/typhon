"""`min` and `max` by a key over what only gives `None`, where a number or something else could be, too."""

from collections.abc import Iterator


def pauses(count: int) -> Iterator[None]:
    for _ in range(count):
        yield


def nothing(value: int) -> None:
    pass


def show(value: int | None) -> str:
    return f"<{value}>"


number: int | None = min(pauses(2), key=str)
part: float | None = max(pauses(2), key=str)
is_so: bool | None = min(map(nothing, [1, 2]), key=lambda _: 0)
numbers: list[int] | None = max((nothing(i) for i in range(2)), key=str)
either: int | str | None = min(pauses(1), key=str)
anything: object = max(pauses(1), key=str)
print(number, part, is_so, numbers, either, anything)

missing: int | None = max(pauses(0), key=str, default=None)
print(missing, show(min(pauses(1), key=str)))

both: tuple[int | None, str] = min(pauses(1), key=str), "a"
several: list[int | None] = [min(pauses(1), key=str), 1]
named: dict[str, float | None] = {"a": max(pauses(1), key=str), "b": 0.5}
print(both, several, named, [min(map(nothing, [1, 2]), key=lambda _: 0)])

number = 3
number = max(pauses(2), key=str)
print(number, number is None)
