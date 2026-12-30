"""Data descriptors that keep their values in the object."""

import sys
from typing import Any


class Positive:
    def __init__(self, least: int = 0) -> None:
        self.least = least
        self.name = ""

    def __set_name__(self, owner: type, name: str) -> None:
        print("named", owner.__name__, name)
        self.name = name

    def __get__(self, obj: Any, owner: type | None = None) -> int:
        print("get", obj is None, "?" if owner is None else owner.__name__)
        value: int = obj.__dict__[self.name]
        return value

    def __set__(self, obj: Any, value: int) -> None:
        if value < self.least:
            raise ValueError(f"{self.name} has to be at least {self.least}")
        obj.__dict__[self.name] = value


class Order:
    count = Positive(1)
    price = Positive()
    label = "order"

    def __init__(self, count: int, price: int) -> None:
        self.count = count
        self.price = price
        self.note = "new"

    def total(self) -> int:
        return self.count * self.price


class Big(Order):
    extra = Positive(5)

    def __init__(self) -> None:
        super().__init__(100, 2**70)
        self.extra = 7


order = Order(len(sys.argv), 5)
print(order.total(), order.note, order.label)
order.count = 9
print(order.count, vars(order))
order.price += 1
print(order.total())
try:
    order.count = 0
except ValueError as error:
    print(error)
big = Big()
print(big.total(), big.extra, big.count)
print(hasattr(big, "extra"), hasattr(big, "count"), getattr(big, "price"))
name = "count" if len(sys.argv) < 9 else "price"
print(getattr(order, name))
setattr(order, name, 12)
print(getattr(order, name), order.count)
