"""Numbers, objects and lists of which nobody said enough, with what would be enough."""


def is_same(one: object, other: object) -> bool:
    return one is other


def power(base: float, exponent: float) -> float:
    return base**exponent


def shift(number: int, by: int) -> int:
    return number << by


def whole_power(base: int, exponent: int) -> int:
    return base**exponent


def fill(items: list[int], step: int) -> None:
    items[::step] = [1, 2]


def last(items: list[int], number: int) -> int:
    if number >= 3 and len(items) >= number:
        return items[number - 1] + 10 // number
    return items[-1]


print(is_same(1, 2), power(1.5, 2.5), shift(1, 2), whole_power(2, 3), last([1, 2, 3], 3))
fill([1, 2, 3], 2)
