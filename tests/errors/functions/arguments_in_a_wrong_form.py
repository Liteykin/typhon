"""Arguments that a function doesn't have, a generator where a list is wanted, and names that aren't text."""


def double(number: int) -> int:
    return number * 2


def show(numbers: list[int]) -> None: ...


def count(**numbers: int) -> int:
    return len(numbers)


print(double(number=1, factor=2), max(1, 2, key=lambda number: -number))
show(number for number in [1])
show(numbers=(number for number in [1]))
print(count(**{1: 2}))
