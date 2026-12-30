"""A text that a module variable has too, and that only grows in one of them."""

import sys
from collections.abc import Callable, Iterator

one = len(sys.argv)
PREFIX = "bc" * one
total = "t" * one


def plain() -> str:
    text = PREFIX
    text += "xy"
    return text


def chosen(more: int | str) -> str:
    text = PREFIX
    text += more if isinstance(more, str) else "--"
    return text


def twice(more: str) -> tuple[str, str]:
    a = b = PREFIX
    a += more
    b += more * 2
    a += b
    return a, b


def in_a_loop(count: int) -> str:
    text = PREFIX
    for i in range(count):
        text += str(i)
        if i % 3 == 1:
            text = PREFIX
    return text


def itself() -> str:
    text = PREFIX
    text += text
    text += PREFIX
    return text


def kept() -> Callable[[], str]:
    text = PREFIX
    text += "?"

    def show() -> str:
        return text + PREFIX

    return show


def steps() -> Iterator[str]:
    text = PREFIX
    for i in range(3):
        text += str(i)
        yield text
        text = PREFIX


def add(more: str) -> str:
    global total
    before = total
    total += more
    before += "|"
    return before


def swap() -> None:
    global total
    text = total
    text += "!"
    total = text
    text += "?"


print(plain(), PREFIX)
print(chosen("u"), chosen(one), chosen(PREFIX), PREFIX)
print(twice("-"), PREFIX)
print(in_a_loop(6), PREFIX)
print(itself(), PREFIX)
print(kept()(), PREFIX)
print(list(steps()), PREFIX)
print(add("1"), add("2"), total)
swap()
print(total)

copy = PREFIX
copy += "!"
print(copy, PREFIX)
words = {PREFIX: 1}
for word in list(words):
    word += "s"
    print(word, words, PREFIX)
names = [PREFIX, total]
name = names[0]
name += "s"
print(name, names, PREFIX)
