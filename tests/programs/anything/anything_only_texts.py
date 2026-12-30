"""The only values in an `Any` are texts and a list of them."""

from typing import Any


def f(x: Any) -> Any:
    return x + x, x * 2, x[0], len(x), x[1:]


print(f("abc"), sorted(["b", "a"]))
xs: list[Any] = ["b", "a"]
print(sorted(xs), "".join(xs), min(xs))
