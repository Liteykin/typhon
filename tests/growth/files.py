"""Many ways to manage something, and to format numbers."""

from collections.abc import Iterator
from contextlib import contextmanager

total = 0.0


# Repeated:
@contextmanager
def opened_0(name: str) -> Iterator[str]:
    yield f"{name:>10}"


class Held_0:
    def __enter__(self) -> int:
        return 0

    def __exit__(self, *rest: object) -> None:
        pass


with opened_0("file") as file, Held_0() as held:
    total += len(file) + held + float(f"{0:.2f}")
# Once:
print(total)
