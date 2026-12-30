"""Operators of a program's own classes, called for values that are an `Any`."""

from typing import Any


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __add__(self, other: object) -> "Money":
        if isinstance(other, Money):
            return Money(self.cents + other.cents)
        if isinstance(other, int):
            return Money(self.cents + 100 * other)
        return NotImplemented

    def __radd__(self, other: object) -> "Money":
        if isinstance(other, int):
            return Money(self.cents + 100 * other)
        return NotImplemented

    def __lt__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return NotImplemented
        return self.cents < other.cents

    def __neg__(self) -> "Money":
        return Money(-self.cents)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Money) and self.cents == other.cents

    def __hash__(self) -> int:
        return hash(self.cents)

    def __repr__(self) -> str:
        return f"{self.cents / 100:.2f}€"


class Shelf:
    def __init__(self) -> None:
        self.items: dict[str, int] = {}

    def __getitem__(self, name: str) -> int:
        return self.items[name]

    def __setitem__(self, name: str, count: int) -> None:
        self.items[name] = count

    def __delitem__(self, name: str) -> None:
        del self.items[name]

    def __contains__(self, name: str) -> bool:
        return name in self.items

    def __len__(self) -> int:
        return len(self.items)

    def __iadd__(self, name: str) -> "Shelf":
        self.items[name] = self.items.get(name, 0) + 1
        return self

    def __int__(self) -> int:
        return sum(self.items.values())


class Names:
    def __init__(self, names: list[str]) -> None:
        self.names = names

    def __iter__(self) -> "Names":
        return self

    def __next__(self) -> str:
        if not self.names:
            raise StopIteration
        return self.names.pop(0)


def ops(a: Any, b: Any) -> None:
    for name in ("+", "-", "<", ">", "==", "[]", "in"):
        try:
            if name == "+":
                r: Any = a + b
            elif name == "-":
                r = a - b
            elif name == "<":
                r = a < b
            elif name == ">":
                r = a > b
            elif name == "==":
                r = a == b
            elif name == "[]":
                r = a[b]
            else:
                r = b in a
            print(name, r)
        except (TypeError, KeyError, IndexError) as e:
            print(name, type(e).__name__, e)


ops(Money(150), Money(50))
ops(3, Money(25))
ops(3, 4)
ops("a", Money(1))
ops([Money(1), Money(2)], [Money(1), Money(3)])
ops(Money(1), 'a')


def shelf(s: Any) -> None:
    s["a"] = 3
    s += "b"
    s += "a"
    print(s["a"], s["b"], "b" in s, "c" in s, len(s), int(s))
    s["b"] += 10
    del s["a"]
    print(int(s), bool(s))
    try:
        print(s["zz"])
    except KeyError as e:
        print("KeyError", e)
    try:
        print(-s)
    except TypeError as e:
        print(e)


shelf(Shelf())


def least(xs: Any) -> Any:
    return min(xs), max(xs), sorted(xs), -xs[0]


print(least([Money(5), Money(3), Money(9)]), least([3, 1, 2]))
