"""Arguments that a call gives twice, or that the function doesn't have."""


def show(name: str, count: int, *, end: str = "") -> None:
    print(name, count, end)


show("a", 1, name="b")
show(name="a", count=1, end="b", **{"end": "c"})
print("a", sep="", **{"sep": "b"})
round(number=2.5, ndigits=1)
sorted([1], key=None, reverse=1)
sorted([1], fast=True)
max(1, 2, default=3)
range()
range(1, 2, 3, 4)
print(id(5), id("a"))
isinstance(5)
open("a", "r", mode="r")
