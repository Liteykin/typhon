"""Tuples as keys of a dictionary that is an `Any`."""

from typing import Any


def get(v: Any, key: Any) -> Any:
    return v[key]


v: Any = {(1, 2): 5}
print(v[(1, 2)], (1, 2) in v, v == {(1, 2): 5})
xs: list[Any] = [(1, 2), (1,)]
print(get(v, (1, 2)), xs[0] in v, xs[1] in v)
w: Any = {(1, "a"): 5, (2, "b"): 6}
print(w[(1, "a")], (2, "b") in w, get(w, (2, "b")))
print({k: n for k, n in w.items()})
for k in v:
    print(k, v[k])
