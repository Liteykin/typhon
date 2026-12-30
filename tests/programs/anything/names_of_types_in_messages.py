"""Messages about an `Any` name the module of a type that Python has in C, and some of them that of every type."""

from collections.abc import Callable
from datetime import date
from decimal import Decimal
from fractions import Fraction
from typing import Any


class Own:
    pass


class Around:
    class Inside:
        pass


number: Any = 3
text: Any = "a"
items: Any = [1]
pair: Any = (1,)


def put(x: Any) -> Any:
    x["a"] = 1
    return None


def take(x: Any) -> Any:
    del x["a"]
    return None


def unpack(x: Any) -> Any:
    a, b = x
    return a


def go_over(x: Any) -> Any:
    for each in x:
        return each
    return None


with_own: list[Callable[[Any], Any]] = [
    lambda x: x + number,
    lambda x: text + x,
    lambda x: items + x,
    lambda x: pair + x,
    lambda x: x < number,
]
with_all: list[Callable[[Any], Any]] = [
    lambda x: number - x,
    lambda x: text * x,
    lambda x: x in text,
    lambda x: items[x],
    lambda x: text[x],
    lambda x: round(number, x),
    lambda x: "".join([text, x]),
    lambda x: text.count(x),
    lambda x: "%d" % (x,),
    lambda x: "%c" % (x,),
    lambda x: "%*d" % (x, 3),
    lambda x: b"%b" % (x,),
    lambda x: b"%c" % (x,),
    lambda x: round(x),
    lambda x: int(x),
    lambda x: abs(x),
    lambda x: -x,
    lambda x: ~x,
    lambda x: x["a"],
    put,
    take,
    unpack,
    go_over,
    lambda x: len(x),
    lambda x: number in x,
]


def tell(x: Any, action: Callable[[Any], Any]) -> None:
    try:
        print(action(x))
    except (AttributeError, TypeError) as error:
        print(" ", error)


for some in [date(2026, 12, 31), Own(), Around.Inside()]:
    print(type(some).__name__)
    for action in with_all:
        tell(some, action)
for some in [Own(), Around.Inside()]:
    for action in with_own:
        tell(some, action)

print("numbers")
for some in [Fraction(1, 2), Decimal(1)]:
    for action in with_all[-7:]:
        tell(some, action)
