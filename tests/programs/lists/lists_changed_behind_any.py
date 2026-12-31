"""Lists, sets and dictionaries that a call changes behind an `Any` or a union, and what its caller knows of them."""

from typing import Any


# A `try` keeps each function a call.
def change_list(items: Any, how: str) -> None:
    try:
        if how == "append":
            items.append(4)
        elif how == "extend":
            items.extend([5, 6, 7, 8, 9, 10, 11])
        elif how == "insert":
            items.insert(0, 12)
        elif how == "set":
            items[0] = 13
        elif how == "pop":
            items.pop()
        elif how == "remove":
            items.remove(13)
        elif how == "del":
            del items[0]
        else:
            items.clear()
    except ValueError:
        print("not there")


def show_list(numbers: list[int]) -> None:
    for how in ["append", "extend", "insert", "set", "pop", "remove", "del", "clear"]:
        before = len(numbers), numbers[0]
        change_list(numbers, how)
        print(how, before, len(numbers), numbers[0] if numbers else None, numbers)


show_list([1, 2, 3])


def change_dictionary(ages: Any, how: str) -> None:
    try:
        if how == "set":
            ages["c"] = 3
        elif how == "update":
            ages.update({"d": 4, "e": 5})
        elif how == "setdefault":
            ages.setdefault("f", 6)
        elif how == "pop":
            ages.pop("a")
        elif how == "popitem":
            ages.popitem()
        elif how == "del":
            del ages["b"]
        else:
            ages.clear()
    except ValueError:
        print("not there")


def show_dictionary(ages: dict[str, int]) -> None:
    for how in ["set", "update", "setdefault", "pop", "popitem", "del", "clear"]:
        before = len(ages), ages.get("a")
        change_dictionary(ages, how)
        print(how, before, len(ages), ages.get("a"), ages)


show_dictionary({"a": 1, "b": 2})


def change_set(names: Any, how: str) -> None:
    try:
        if how == "add":
            names.add("c")
        else:
            names.discard("a")
    except ValueError:
        print("not there")


def show_set(names: set[str]) -> None:
    for how in ["add", "discard"]:
        before = len(names), "a" in names
        change_set(names, how)
        print(how, before, len(names), "a" in names)


show_set({"a", "b"})


def change_inside(box: dict[str, Any], rows: list[Any], *more: Any, **named: Any) -> None:
    try:
        box["first"].append(1)
        rows[0].append(2)
        more[0].append(3)
        named["last"].append(4)
    except ValueError:
        print("not there")


def show_inside(first: list[int], second: list[int], third: list[int], fourth: list[int]) -> None:
    before = len(first), len(second), len(third), len(fourth)
    change_inside({"first": first}, [second], third, last=fourth)
    print(before, len(first), len(second), len(third), len(fourth), first, second, third, fourth)


show_inside([], [1], [1, 2], [1, 2, 3])


def take_first(items: list[int] | dict[int, int]) -> None:
    try:
        del items[0]
    except ValueError:
        print("not there")


def change_either(items: list[int] | dict[int, int]) -> None:
    try:
        items[0] = 7
    except ValueError:
        print("not there")


def show_either(numbers: list[int], squares: dict[int, int]) -> None:
    for change in [change_either, take_first]:
        before = len(numbers), numbers[0], len(squares)
        change(numbers)
        change(squares)
        print(before, len(numbers), numbers[0], len(squares), numbers, squares)


show_either([1, 2, 3], {1: 1})


class Node:
    def __init__(self, name: str) -> None:
        self.name = name * 2


def lose(nodes: Any, how: str) -> None:
    try:
        if how == "clear":
            nodes.clear()
        elif how == "pop":
            nodes.pop()
        elif how == "set":
            nodes[0] = Node("new")
        else:
            del nodes[0]
    except ValueError:
        print("not there")


def still_there(how: str) -> None:
    nodes = [Node("first")]
    first = nodes[0]
    lose(nodes, how)
    # This would get the memory of the first one.
    other = Node("other")
    print(how, first.name, other.name, len(nodes))


for way in ["clear", "pop", "set", "del"]:
    still_there(way)
