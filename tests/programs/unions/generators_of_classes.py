"""A loop over what a dictionary or the generator of a class gives."""

from collections.abc import Iterator


class Pairs:
    def items(self) -> Iterator[tuple[str, int]]:
        yield "a", 1
        yield "b", 2


class One:
    def items(self) -> Iterator[tuple[str, int]]:
        yield "c", 3


def show(x: Pairs | One | dict[str, int]) -> None:
    for item in x.items():
        print(item)
    for key, value in x.items():
        print(key, value)


show(Pairs())
show(One())
show({"d": 4})
