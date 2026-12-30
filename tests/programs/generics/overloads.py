"""`@overload` for functions and methods: each call gets the result of its own version."""

from typing import TypeVar, overload

T = TypeVar("T")


@overload
def double(x: int) -> int: ...


@overload
def double(x: str) -> str: ...


def double(x: int | str) -> int | str:
    if isinstance(x, int):
        return x * 2
    return x + x


@overload
def find(items: list[T], place: int) -> T | None: ...


@overload
def find(items: list[T], place: int, default: T) -> T: ...


def find(items, place, default=None):
    if 0 <= place < len(items):
        return items[place]
    return default


@overload
def parse(text: str, default: None = None) -> int | None: ...


@overload
def parse(text: str, default: int) -> int:
    """With a default, there is always a number."""
    ...


def parse(text: str, default: int | None = None) -> int | None:
    if text.isdigit():
        return int(text)
    return default


class Row:
    def __init__(self, values: list[int]) -> None:
        self.values = values

    @overload
    def __getitem__(self, key: int) -> int: ...

    @overload
    def __getitem__(self, key: str) -> list[int]: ...

    def __getitem__(self, key: int | str) -> int | list[int]:
        """The code itself."""
        if isinstance(key, str):
            return [v for v in self.values if str(v).startswith(key)]
        return self.values[key]

    @overload
    def add(self, other: int) -> "Row": ...

    @overload
    def add(self, other: "Row", *, twice: bool = ...) -> "Row": ...

    def add(self, other: "int | Row", twice: bool = False) -> "Row":
        if isinstance(other, Row):
            more = other.values * 2 if twice else other.values
            return Row(self.values + more)
        return Row([v + other for v in self.values])


class Loud(Row):
    @overload
    def add(self, other: int) -> Row: ...

    @overload
    def add(self, other: Row, *, twice: bool = ...) -> Row: ...

    def add(self, other: int | Row, twice: bool = False) -> Row:
        print("adding", "a number" if isinstance(other, int) else f"{len(other.values)} values")
        return super().add(other)


print(double(4), double("ab"), double(double(3)))
print(find([1, 2], 5), find([1, 2], 1), find(["a"], 3, "z"), find([2.5], 0, 1.5))
print(parse("12"), parse("x"), parse("x", 5) + 1, parse("7", default=1) + 1, parse("y", None))
row = Row([1, 12, 3])
print(row[1] + 1, row["1"], row.add(5).values, row.add(row, twice=True).values)
rows: list[Row] = [Row([1]), Loud([2])]
for one in rows:
    print(one.add(1).values, one.add(row).values)
number: int = parse("44", 0)
print(number)
