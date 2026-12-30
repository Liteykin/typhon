"""Changing an attribute of something that can be a namespace or anything else."""

from types import SimpleNamespace
from typing import Any


class Counted:
    def __init__(self) -> None:
        self.k = 5


def change(i: Any) -> None:
    try:
        i.k += 1
        print(i.k)
    except AttributeError as e:
        print(e)


change(Counted())
change(SimpleNamespace(k=2))
change(None)
m = SimpleNamespace(inner=SimpleNamespace(k=1, name="a"), b=3)
i = m.inner
i.k *= 7
i.name += "b"
print(m)
