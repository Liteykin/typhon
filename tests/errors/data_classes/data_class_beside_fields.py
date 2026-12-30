"""Attributes without a type are no fields, so methods can't set them."""

from dataclasses import dataclass


@dataclass
class Account:
    owner: str
    total = 0
    log = [""]

    def pay(self, amount: int) -> None:
        self.total = amount
        self.log = ["paid"]


@dataclass
class Savings(Account):
    rate: float


print(Savings("Ann", 2.5))


@dataclass
class Point:
    x: int


@dataclass(eq=False)
class Place(Point):
    name: str


print(Place(1, "a") == Place(1, "b"))
