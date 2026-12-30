"""`id` tells objects apart for as long as a variable has them, also if they have several types."""

import sys


class Box:
    def __init__(self, items: list[int]) -> None:
        self.items = items


class Bag:
    pass


def of_list(value: list[int]) -> int:
    return id(value)


def of_some(value: list[int] | dict[str, int]) -> int:
    return id(value)


def of_objects(value: Box | Bag | list[str]) -> int:
    return id(value)


def inside() -> bool:
    items = [len(sys.argv)]
    first = id(items)
    return first == id([len(sys.argv)])


count = len(sys.argv)
numbers = [count]
print(of_list(numbers) == of_list([count]))
others = [count]
print(id(others) == id([count]))
print(inside())

boxes = [Box([count]), Box([count])]
print(id(boxes[0]) == id(Box([count])), id(boxes[0].items) == id([count]))

names = {"a": count}
print(of_some(numbers) == id(numbers), of_some(names) == id(names), of_some(numbers) == of_some(names))
print(of_some(numbers) == of_some([count]))

box, bag, words = Box([1]), Bag(), ["a"]
print(of_objects(box) == id(box), of_objects(bag) == id(bag), of_objects(words) == id(words))
print(len({of_objects(box), of_objects(bag), of_objects(words)}))
