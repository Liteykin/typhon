"""`xs += xs` and `xs.extend(xs)`, also behind a union and an `Any`."""

from typing import Any


def twice(x: Any, y: Any) -> Any:
    x += y
    return x


xs = [1, 2]
xs += xs
print(xs)
xs.extend(xs)
print(xs)
both: list[int] | tuple[int, ...] = xs
if isinstance(both, list):
    both += both
print(both)
each: Any = [1, 2]
print(twice(each, each), each)
