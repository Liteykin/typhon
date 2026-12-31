"""`match`, `type(...)` and functions that tell types see every tuple that an `object` can be."""

from collections.abc import Iterator
from dataclasses import dataclass
from typing import TypeIs


@dataclass
class Holder:
    value: object


def is_row(value: object) -> TypeIs[tuple[object, ...]]:
    return isinstance(value, tuple)


def matched(value: object) -> str:
    match value:
        case tuple():
            return f"tuple {len(value)}"
        case [first, *others]:
            return f"list {first} {others}"
        case int(number):
            return f"int {number}"
        case _:
            return "other"


def typed(value: object) -> str:
    if type(value) is tuple:
        return f"tuple {len(value)} {value[0]}"
    return type(value).__name__


def told(value: object) -> str:
    return f"row {len(value)} {value[0]}" if is_row(value) else "no row"


def parts(value: object) -> Iterator[object]:
    if isinstance(value, tuple):
        for part in value:
            yield from parts(part)
    else:
        yield value


def ask(value: int | tuple[float, int] | tuple[int, tuple[str, str]] | list[int] | None) -> None:
    print(matched(value), typed(value), told(value), list(parts(value)), Holder(value))


ask(1)
ask((0.5, 1))
ask((1, ("a", "b")))
ask([1, 2, 3])
ask(None)
