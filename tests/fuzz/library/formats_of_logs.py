"""Formats that are only known while the program runs, as `logging` gets them."""

import logging
import sys
from collections.abc import Callable
from random import Random

numbers = Random(int(sys.argv[1]))
INTS = (0, 1, -1, 5, 42, -42, 1234, -98765, 1234567, 2**40, -(10**20), 65, 97)
FLOATS = (0.0, -0.0, 0.5, -1.5, 3.14159, 1e16, 1.5e-7, -123456.789, 1e100, float("inf"), float("-inf"), float("nan"))
TEXTS = ("", "a", "abc", "hello world", "é", "%d", "it's")


def value() -> object:
    kind = numbers.randrange(10)
    if kind < 4:
        return numbers.choice(INTS)
    if kind < 6:
        return numbers.choice(FLOATS)
    if kind < 8:
        return numbers.choice(TEXTS)
    return numbers.choice((True, False)) if numbers.random() < 0.6 else None


def any_of(parts: str, chance: float) -> str:
    return numbers.choice(parts) if numbers.random() < chance else ""


def place(name: str) -> str:
    flags = any_of("-+ #0", 0.4) + any_of("-+ #0", 0.2)
    width = numbers.choice(("", "", "1", "5", "12", "*" if name == "" else "8"))
    precision = numbers.choice(("", "", "", ".", ".0", ".2", ".7", ".*" if name == "" else ".3"))
    return "%" + name + flags + width + precision + any_of("lhL", 0.05) + numbers.choice("dddisssraxXoeEfFgGc%uyq")


def percent() -> None:
    count = numbers.randrange(4)
    text = "".join([place("") + numbers.choice(("", " ", "x", "é")) for _ in range(count)])
    args = tuple([value() for _ in range(count + numbers.choice((0, 0, 0, 1, text.count("*"))))])
    # A `*` takes its width from them, and nobody has the memory for some of those.
    if "*" in text and any(isinstance(arg, int) and arg > 10**5 for arg in args):
        return
    record = logging.LogRecord("name", 20, "path", 1, text, args, None)
    try:
        print(repr(text), args, repr(record.getMessage()) if args else "")
    except (TypeError, ValueError, OverflowError) as error:
        print(type(error).__name__, error)


def named() -> None:
    names: dict[str, object] = {"a": value(), "b": value()}
    text = "".join([place(numbers.choice(("(a)", "(b)", "(c)", "(a)"))) + " " for _ in range(numbers.randrange(1, 4))])
    record = logging.LogRecord("name", 20, "path", 1, text, (names,), None)
    try:
        print(repr(text), names, repr(record.getMessage()))
    except (TypeError, ValueError, OverflowError, KeyError) as error:
        print(type(error).__name__, error)


def spec() -> str:
    result = ""
    if numbers.random() < 0.4:
        result = any_of("*x 0", 0.5) + numbers.choice("<>=^")
    result += any_of("+- ", 0.3) + any_of("z", 0.1) + any_of("#", 0.15) + any_of("0", 0.2)
    result += numbers.choice(("", "", "1", "6", "10", "15")) + any_of(",_", 0.3)
    result += numbers.choice(("", "", "", ".0", ".1", ".3", ".10", "."))
    return result + numbers.choice(("", "", "", "d", "s", *"bcdeEfFgGnoxX%qQ"))


def braces() -> None:
    chosen, given = value(), spec()
    text = "{{" + "{user" + numbers.choice(("", "", "!r", "!s", "!a")) + (":" + given if given else "") + "}"
    formatter = logging.Formatter(text, style="{", validate=False, defaults={"user": chosen})
    record = logging.LogRecord("name", 20, "path", 1, "", (), None)
    try:
        print(repr(text), chosen, repr(formatter.format(record)))
    except (TypeError, ValueError, OverflowError) as error:
        print(text, repr(chosen), type(error).__name__, error)


kinds: list[Callable[[], None]] = [percent, named, braces, braces]
for _ in range(60):
    numbers.choice(kinds)()
