"""`sum`, `max` and `min` of a list that is only made for them."""

import sys

ONE = len(sys.argv)


def told(number: int) -> int:
    print("asks for", number, end="; ")
    return number * 10


def shrinks(items: list[int]) -> int:
    return items.pop() if len(items) > 2 else 1


def fails(numbers: list[int]) -> int:
    try:
        return sum([100 // number for number in numbers])
    except ZeroDivisionError as error:
        print(error)
        return -1


def nothing(numbers: list[int]) -> None:
    print(sum([n for n in numbers if n > 100]), sum([n / 2 for n in numbers if n > 100], 0.0))
    try:
        print(max([n for n in numbers if n > 100]))
    except ValueError as error:
        print(error)
    try:
        print(min([n / 2 for n in numbers if n > 100]))
    except ValueError as error:
        print(error)


numbers = [3, ONE, 4, 1, 5]
print(sum([told(n) for n in numbers if n > 1]))
print(max([told(n) for n in numbers]), min([-n for n in numbers]))
print(sum([shrinks(numbers) for n in numbers]), numbers)
print(fails([1, 2, ONE - 1, 5]), fails([1, 2, ONE]))
nothing(numbers)
print(sum([0.1 * ONE for _ in range(10)]), sum([1e100, float(ONE), -1e100]), sum([x for x in (1e100, float(ONE), -1e100)]))
print(sum([n > 1 for n in numbers]), max([n > 1 for n in numbers]))
print(sum([2**62 * n for n in numbers]), max([2**62 * n for n in numbers]))
print(sum([a * b for a in numbers for b in numbers if a != b]), sum([(last := n) for n in numbers]), last)
print(max([float("nan"), float(ONE)]), max([x for x in (1.0, float("nan"), 2.0 * ONE)]), min([-0.0 * n for n in numbers]))
print(sum([n for n in numbers], ONE), max([n for n in numbers], key=lambda n: -n), max([n for n in numbers], default=0))
print(sum([sum([a * b for a in numbers]) for b in numbers]))
print(max([str(n) for n in numbers]), min([(n % 2, n) for n in numbers]))
