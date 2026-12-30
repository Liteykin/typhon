"""Variables that a path leaves without a value, and one where strict mode knows better."""

import sys


def last(items: list[str]) -> str:
    for item in items:
        pass
    return item


def named(a: int) -> int:
    if a > 3 and (b := a // 2) > 7:
        print(b)
    return b


def tried(text: str) -> int:
    try:
        x = int(text)
    except ValueError:
        print("no number")
    return x


def proven(a: int) -> int:
    if a > 1:
        x = 1
    elif a < 3:
        x = 2
    return x


print(last(sys.argv), named(len(sys.argv)), tried("3"), proven(len(sys.argv)))

for i in range(len(sys.argv)):
    y = i
print(y)
