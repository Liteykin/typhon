"""Variables of comprehensions and lambdas in a module and in a class, with items that are `None` and others that aren't."""

from collections.abc import Iterator


class Twice:
    def __init__(self) -> None:
        self.left = 2

    def __iter__(self) -> "Twice":
        return self

    def __next__(self) -> None:
        if self.left == 0:
            raise StopIteration
        self.left -= 1


def nothing(number: int) -> None:
    pass


def show(value: int | None) -> str:
    return f"<{value}>"


def shown() -> list[str]:
    return [show(x) for x in Twice()] + [show(x) for x in map(nothing, [1])]


numbers = [3, 1, 2]
print([x for x in numbers], [y + x for x in numbers for y in (x, 10)])
print(sorted(numbers, key=lambda a: a), sorted(numbers, key=lambda a: -a), max(numbers, key=lambda a: a % 3))
print({x: str(x) for x in numbers}, {x % 2 for x in numbers}, sum(x * x for x in numbers), all(x > 0 for x in numbers))

print([show(x) for x in Twice()], [str(x) for x in Twice()], [show(x) for x in map(nothing, numbers)])
print([x is None for x in Twice()], [show(x) if x is None else "never" for x in Twice()], shown())
print([show(x) for _ in numbers for x in Twice()])
print({n: show(x) for n, x in zip(numbers, [None, 5, None])})

for x in Twice():
    kept: int | None = x
    print(show(x), kept, [show(x) for _ in range(2)])

for number in numbers:
    print(number, [show(number) for number in Twice()], number)


class Table:
    numbers = [n * 2 for n in range(3)]
    texts = [show(n) for n in Twice()]
    ordered = sorted([5, 7, 6], key=lambda n: -n)

    def rows(self) -> Iterator[int | None]:
        for n in Twice():
            yield n
        yield from [n for n in self.numbers]


print(Table.numbers, Table.texts, Table.ordered, list(Table().rows()))
