"""The `__hash__` of a key divides by zero."""


class Money:
    def __init__(self, amount: int, rate: int) -> None:
        self.amount = amount
        self.rate = rate

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Money) and self.amount // self.rate == other.amount // other.rate

    def __hash__(self) -> int:
        return hash(self.amount // self.rate)


def known(money: Money, all: dict[Money, str]) -> bool:
    return money in all


names = {Money(4, 2): "two", Money(9, 3): "three"}
print(known(Money(2, 1), names))
print(known(Money(2, 0), names))
