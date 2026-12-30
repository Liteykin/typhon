"""Exceptions that are data classes."""

from dataclasses import dataclass, field


@dataclass
class Odd(Exception):
    more: list[int] = field(default_factory=list)
    code: int = 3


@dataclass
class Bad(Exception):
    code: int


try:
    raise Odd()
except Odd as error:
    print(error.code, error.more, error)
raise Bad(3)
