"""Methods for operators that an `Any` can't be asked for."""

from typing import Any


class Table:
    def __getitem__(self, *keys: int) -> int:
        return keys[0]


def ask(value: Any) -> None:
    print(value[2])


ask(Table())
