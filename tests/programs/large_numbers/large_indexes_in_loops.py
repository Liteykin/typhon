"""The same in loops, where a check can move out of the loop."""

import sys

one = len(sys.argv)


def look(xs: list[int], i: int, n: int) -> int:
    total = 0
    for _ in range(n):
        total += xs[i]
    return total


def change(xs: list[int], i: int, n: int) -> list[int]:
    for k in range(n):
        xs[i] = k
    return xs


def letter(text: str, i: int, n: int) -> str:
    found = ""
    while len(found) < n:
        found += text[i]
    return found


def put(data: bytearray, x: int, n: int) -> bytearray:
    for k in range(n):
        data[k] = x
    return data


def either(xs: list[int], i: int, first: bool) -> int:
    total = 0
    if first:
        total += xs[i]
    else:
        total -= xs[i]
    return total + xs[i]


def inside(x: int, n: int) -> int:
    found = 0
    for k in range(n):
        if 0 <= x < 100:
            found += k
        test = 0 <= x < 100
        found += test
    return found


big = 2**70 * one
print(inside(big, 3), inside(7, 3), inside(-big, 3))
for n in range(3):
    for i in (big, -big, 5, 1, -1):
        for step in range(5):
            try:
                match step:
                    case 0:
                        print(look([1, 2], i, n))
                    case 1:
                        print(change([1, 2], i, n))
                    case 2:
                        print(letter("abc", i, n))
                    case 3:
                        print(put(bytearray(b"abc"), i, n))
                    case _:
                        print(either([1, 2], i, n > 1))
            except (IndexError, ValueError) as error:
                print(type(error).__name__, error)
