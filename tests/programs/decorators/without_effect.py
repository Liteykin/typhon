"""Decorators and names of `typing` that say something to other tools."""
import typing
from typing import Any, LiteralString, dataclass_transform, no_type_check


@typing.no_type_check
def one(x: int) -> int:
    return x + 1


@no_type_check
def two(x: int) -> int:
    return x + 2


@dataclass_transform(kw_only_default=True)
def model(cls: type[Any]) -> type[Any]:
    return cls


def query(text: LiteralString) -> str:
    return "SELECT " + text


print(one(1), two(1), query("x"))
