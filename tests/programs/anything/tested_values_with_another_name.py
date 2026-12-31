"""A value that a test found to be a list or a dictionary keeps its items when it gets another name."""

from typing import Any


class Box:
    def __init__(self) -> None:
        self.data: Any = None


class Shape:
    def area(self) -> int:
        return 0


class Circle(Shape):
    def area(self) -> int:
        return 3


class Square(Shape):
    def area(self) -> int:
        return 4


def look(value: Any) -> None:
    if isinstance(value, list):
        whole: Any = value
        print("new", whole[0], len(whole))
        for item in whole:
            print("loop", item)
        again: Any = 1
        again = value
        print("set later", again[0])
        box = Box()
        box.data = value
        print("attribute", box.data[0])
        filled: Any = value or [1]
        print("or", filled[0])
        thing: object = value
        if isinstance(thing, list):
            print("tested twice", thing[0])
        value = value
        print("itself", value[-1])
    elif type(value) is dict:
        table: Any = value
        print("dictionary", table["a"], list(table.items()))


def after_a_return(value: object) -> None:
    if not isinstance(value, list):
        return
    whole: Any = value
    print("after", whole[0])


def without_any(value: list[int] | list[int | str]) -> None:
    whole: list[int] | list[int | str] | str = value
    print("union", whole[0], len(whole))


def pick(number: int) -> Circle | Square:
    return Circle() if number else Square()


def show(number: int) -> None:
    shape: Shape | int = pick(number)
    print("classes", shape.area())


numbers: list[int] = [5, 6]
halves: list[float | None] = [1.5, None]
names: list[str | None] = [None, "Ada"]
ages: dict[str, int] = {"a": 36}
heights: dict[str, float] = {"a": 1.75}
mixed: list[int | str] = ["x", 2]
for items in (numbers, halves, names):
    look(items)
    after_a_return(items)
look(ages)
look(heights)
without_any(numbers)
without_any(mixed)
show(0)
show(1)
