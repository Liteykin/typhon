"""`__eq__`, `__hash__`, `__lt__` and `__repr__` of objects in lists, tuples, dictionaries and data classes."""

from dataclasses import dataclass


class Money:
    def __init__(self, amount: int, unit: str) -> None:
        self.amount = amount
        self.unit = unit

    def __repr__(self) -> str:
        return f"{self.amount} {self.unit}"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return NotImplemented
        return self.amount == other.amount and self.unit == other.unit

    def __hash__(self) -> int:
        return hash((self.amount, self.unit))

    def __lt__(self, other: "Money") -> bool:
        return self.amount < other.amount


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def __repr__(self) -> str:
        return f"<{self.x},{self.y}>"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x == other.x and self.y == other.y

    def __hash__(self) -> int:
        return self.x * 31 + self.y


@dataclass
class Bill:
    name: str
    total: Money
    where: Point | None


def show(items: list[Money]) -> None:
    print("items:", items)
    print(f"{items} and {(items, 1)}")


wallet = [Money(5, "EUR"), Money(3, "USD"), Money(9, "CHF"), Money(3, "EUR")]
show(wallet)
print(Money(3, "USD") in wallet, Money(4, "USD") in wallet, Money(4, "USD") not in wallet)
print(wallet.index(Money(9, "CHF")), wallet.count(Money(5, "EUR")))
wallet.remove(Money(3, "USD"))
print(wallet, len(wallet))
print(sorted(wallet), sorted(wallet, reverse=True))
wallet.sort()
print(wallet, min(wallet), max(wallet))
print([Money(1, "a")] == [Money(1, "a")], [Money(1, "a")] == [Money(2, "a")], [Money(1, "a")] != [Money(1, "a")])
print(
    (1, Money(1, "a")) == (1, Money(1, "a")),
    (1, Money(1, "a")) < (1, Money(2, "a")),
    (1, Money(3, "a")) > (1, Money(2, "a")),
)
print(min((2, Money(1, "x")), (1, Money(7, "y"))), max([(1, Money(1, "x")), (1, Money(7, "y"))]))

prices: dict[Money, int] = {}
for i in range(10):
    key = Money(i % 4, "EUR")
    prices[key] = prices.get(key, 0) + i
print(prices, prices[Money(2, "EUR")], Money(9, "x") in prices)
points = {Point(1, 2), Point(3, 4), Point(1, 2)}
print(len(points), Point(3, 4) in points, Point(4, 3) in points)
spots: dict[str, Point] = {"a": Point(1, 1), "b": Point(2, 2)}
print(spots, spots == {"a": Point(1, 1), "b": Point(2, 2)}, spots == {"a": Point(1, 1), "b": Point(2, 3)})
bills = [Bill("one", Money(1, "EUR"), None), Bill("two", Money(2, "EUR"), Point(7, 8))]
print(bills)
print(bills[0] == Bill("one", Money(1, "EUR"), None), bills[1] == Bill("two", Money(2, "EUR"), Point(7, 9)))
print(Bill("two", Money(2, "EUR"), Point(7, 8)) in bills)
maybe: list[Point | None] = [None, Point(1, 1), None]
print(maybe, None in maybe, Point(1, 1) in maybe, maybe.index(Point(1, 1)), maybe.count(None))
print({Point(5, 5): "x"}, {1: [Point(0, 0)]}, {"k": (Point(9, 9), Money(1, "z"))})
