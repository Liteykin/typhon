"""Operators, conversions and methods where the types of a value do them in different ways."""

from decimal import Decimal
from fractions import Fraction


class Length:
    def __init__(self, size: int) -> None:
        self.size = size

    def __neg__(self) -> "Length":
        return Length(-self.size)

    def __int__(self) -> int:
        return self.size

    def __len__(self) -> int:
        return self.size

    def __repr__(self) -> str:
        return f"Length({self.size})"

    def add(self, *, to: str, count: int = 3) -> str:
        return f"{to}{self.size + count}"


class Debt:
    def __init__(self, size: int) -> None:
        self.size = size

    def __neg__(self) -> int:
        return self.size

    def __int__(self) -> int:
        return -self.size

    def __len__(self) -> int:
        return 0

    def __add__(self, other: int) -> str:
        return f"debt and {other}"

    def add(self, *, count: int = 4, to: str) -> None:
        print("more", to, count)


def calculate(x: Fraction | int, y: Fraction | int) -> None:
    print(x + 1, 1 + x, x * y, x - y, x / 2, x**2, -x, abs(x), int(x), float(x))
    print(x < y, x >= y, x == y, 1 < x, max(x, y))


def total(numbers: list[Fraction | int]) -> Fraction | int:
    sum: Fraction | int = 0
    for number in numbers:
        sum += number
        sum = sum * 2
    return sum


class Account:
    def __init__(self) -> None:
        self.sum: Decimal | int = 0

    def add(self, amount: Decimal | int) -> None:
        self.sum += amount
        self.sum -= 1


def measure(thing: Length | Debt, other: Length | int) -> None:
    print(-thing, int(thing), len(thing), -other, int(other), thing.add(to="x"), thing.add(count=9, to="y"))


def more(thing: Debt | int) -> None:
    print(thing + 1)


calculate(3, 4)
calculate(Fraction(1, 2), 3)
calculate(3, Fraction(1, 2))
calculate(Fraction(5, 2), Fraction(-1, 2))
print(total([1, 2, Fraction(1, 3)]), total([4, 5]))
account = Account()
account.add(3)
print(account.sum)
account.add(Decimal("0.5"))
print(account.sum, abs(account.sum), -account.sum, account.sum > 1, 2 + account.sum)
measure(Length(3), 4)
measure(Debt(3), Length(8))
more(Debt(1))
more(1)
