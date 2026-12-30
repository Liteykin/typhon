"""An `__eq__` that also compares with numbers and texts."""


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __eq__(self, other: object) -> bool:
        if isinstance(other, (int, float)):
            return self.cents == other * 100
        if isinstance(other, str):
            return f"{self.cents / 100}" == other
        if not isinstance(other, Money):
            return NotImplemented
        return self.cents == other.cents

    def __hash__(self) -> int:
        return hash(self.cents / 100)


class Coin(Money):
    pass


print(
    Money(500) == 5,
    5 == Money(500),
    Money(500) != 5,
    Money(500) == 5.0,
    Money(550) == "5.5",
    Money(1) == "a",
    Coin(500) == 5,
)
print(Money(500) == Coin(500), Money(500) == Money(501), Money(100) == True)


def f(x: Money | int | None, y: Money | int | None) -> bool:
    return x == y


for a in [Money(200), 2, None, Coin(300)]:
    print([f(a, b) for b in [Money(200), 2, None, Coin(300), 3]])
