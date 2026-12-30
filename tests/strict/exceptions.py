"""Exceptions that nobody catches."""

import sys


class Refused(Exception):
    pass


def number(text: str) -> int:
    return int(text)


def safe(text: str) -> int:
    try:
        return number(text)
    except ValueError:
        return 0


def pay(amount: int) -> None:
    if amount > 100:
        raise Refused("too much")


def lines(path: str) -> int:
    with open(path) as f:
        return len(f.readlines())


def shared(x: str, all: list[str] = []) -> int:
    all.append(x)
    return len(all)


ages = {"Ada": 36}
name = input()
print(safe(name), number(name))
print(ages[name], ages.get(name), max(ages.values()))
ages[name] += 1
pay(safe(name))
print(lines(name), shared(name))
if name not in ages:
    sys.exit("nobody has that name")
