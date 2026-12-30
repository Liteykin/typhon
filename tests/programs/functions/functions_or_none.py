"""Objects with `__call__`, lambdas or `None` in a variable that changes in a loop."""

from collections.abc import Callable


class Scale:
    def __init__(self, by: int) -> None:
        self.by = by

    def __call__(self, x: int) -> int:
        return x * self.by


value = len("abc")
maybe: Callable[[int], int] | None = Scale(4) if value > 2 else None
print(maybe(5) if maybe is not None else None)
other: Callable[[int], int] | None = None if value > 2 else Scale(3)
print(other(5) if other else 0)
f: Callable[[int], int] = Scale(3)
for i in range(4):
    print(f(i))
    if i % 2:
        f = Scale(i)
    else:
        f = lambda x: x + i
g: Callable[[int], int] = lambda x: x
for i in range(4):
    print(g(i))
    g = Scale(i) if i % 2 else abs
