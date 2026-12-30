"""`partial(f, name=a)(b)`, where computing one of the values can change the other one."""

from functools import partial


def add(a: int, b: int) -> int:
    return a * 100 + b


def more() -> int:
    global count
    count += 1
    return count


count = 1
print(partial(add, b=count)(more()))
print(partial(add, b=more())(count))
print(partial(add, b=more())(more()))
