"""Every kind of `default_factory`. Python computes it once, and calls it for each object."""

import collections
import itertools
import uuid
from collections import Counter, deque
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import datetime
from functools import partial
from pathlib import Path


class Config:
    def __init__(self, size: int = 1) -> None:
        self.size = size

    @staticmethod
    def names() -> list[str]:
        return ["a"]

    @classmethod
    def large(cls) -> "Config":
        return cls(100)

    def next(self) -> int:
        self.size += 1
        return self.size


def one() -> int:
    return 1


def two() -> int:
    return 2


def chosen(text: str) -> Callable[[], int]:
    print("once:", text)
    return partial(int, text)


config = Config(5)
make = one


@dataclass
class Everything:
    plain: list[int] = field(default_factory=list)
    typed: list[int] = field(default_factory=list[int])
    table: dict[str, int] = field(default_factory=dict[str, int])
    queue: deque[int] = field(default_factory=collections.deque)
    words: Counter[str] = field(default_factory=Counter[str])
    names: list[str] = field(default_factory=Config.names)
    large: Config = field(default_factory=Config.large)
    number: int = field(default_factory=itertools.count(1).__next__)
    size: int = field(default_factory=config.next)
    variable: int = field(default_factory=make)
    either: int = field(default_factory=one if len("ab") > 2 else two)
    called: int = field(default_factory=chosen("7"))
    small: int = field(default_factory=lambda: make() * 10)
    text: str = field(default_factory=(str))


@dataclass
class Record:
    id: uuid.UUID = field(default_factory=uuid.uuid4)
    made: datetime = field(default_factory=datetime.now)
    folder: Path = field(default_factory=Path.cwd)


make, config = two, Config(50)
first, second = Everything(), Everything(plain=[3])
for each in first, second:
    each.typed.append(1)
    each.table["a"] = 1
    each.queue.append(2)
    each.words["b"] += 1
    print(each.plain, each.typed, each.table, each.queue, each.words, each.names, each.large.size, repr(each.text))
    print(each.number, each.size, each.variable, each.either, each.called, each.small)
old, new = Record(), Record()
print(old.id != new.id, old.made <= new.made, old.folder == Path.cwd())
