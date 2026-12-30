"""Functions behind a type, whose address Python would print."""

from collections.abc import Callable
from dataclasses import dataclass


def one() -> int:
    return 1


@dataclass
class Task:
    name: str
    run: Callable[[], int]


run: Callable[[], int] = one
print(run)
print(f"{run!r}")
print([run], {"run": run})
print(Task("one", one))
print(run is one)
