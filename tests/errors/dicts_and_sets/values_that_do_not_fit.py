"""Dictionaries and sets that get something else than what is in them."""


class A:
    pass


def f(d: dict[str, int], s: set[str], x: int | list[int]) -> None:
    d.update({"a": "b"})
    d.update([(1, 2)])
    d |= {1: 2}
    s.update([1])
    s |= {1}
    d.setdefault("a")
    d.get()
    d.pop("a", 1, 2)
    d.keys(5)
    d.items(1, 2)
    print({x: 1}, {len: 1}, {[1]}, {d: 1})
