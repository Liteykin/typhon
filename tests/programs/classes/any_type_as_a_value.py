# The annotation `type` takes every class, also the built-in ones.
import sys
from dataclasses import dataclass
from typing import Any, Callable


class Unit:
    def __init__(self, size: int = 0) -> None:
        self.size = size


class Small(Unit):
    pass


class Empty:
    pass


def name_of(kind: type) -> str:
    return kind.__name__


def make(kind: type) -> Any:
    return kind()


def convert(kind: type, text: str) -> Any:
    try:
        return kind(text)
    except ValueError as error:
        return str(error)


def is_one(value: object, kind: type | tuple[type, ...]) -> bool:
    return isinstance(value, kind)


def are_all(values: list[Any], kinds: tuple[type, ...]) -> bool:
    return all(isinstance(value, kinds) for value in values)


def describe(kind: type | None = None) -> str:
    if kind is None:
        return "nothing"
    if kind in (int, float):
        return "number"
    return "text" if kind is str else kind.__name__


def class_of(value: Any) -> type:
    return type(value)


number = len(sys.argv)
kinds: list[type] = [int, str, Unit]
print(kinds, [kind.__name__ for kind in kinds], kinds[0] is int, kinds[2] is Unit, kinds[number] is int)
print(name_of(int), name_of(Unit), name_of(type(number)), name_of(type("a")), name_of(type(Small())))
print(make(int), make(str) == "", make(Empty).__class__.__name__, make(Unit).size)
print(convert(int, "5"), convert(int, "x"), convert(float, "2"))
print(is_one(5, int), is_one("a", (int, str)), is_one(2.5, (int, str)), is_one(Small(), Unit), is_one(Unit(), (Small,)))
print(are_all([1, "a"], (int, str)), are_all([1, None], (int, str)))
print(describe(), describe(int), describe(str), describe(Empty))
print(class_of(5), class_of("a"), class_of(None), class_of([1]), class_of(Small()), class_of(5) is int)
print(issubclass(kinds[2], Unit), issubclass(class_of(True), int), issubclass(Small, kinds[2]))

names: dict[type, str] = {int: "i", str: "s", Unit: "u"}
print(names[int], names[type(number)], names[type(Unit())], names.get(float), Unit in names, Small in names)
seen: set[type] = {int, str, Unit}
print(int in seen, float in seen, len(seen), type(number) in seen)


def show_int(value: Any) -> str:
    return f"int {value}"


def show_str(value: Any) -> str:
    return f"str {value}"


handlers: dict[type, Callable[[Any], str]] = {int: show_int, str: show_str}
print([handlers[type(value)](value) for value in [1, "a"]])
schema: list[tuple[str, type]] = [("a", int), ("b", str), ("c", float)]
print({name: kind(text) for (name, kind), text in zip(schema, ["1", "2", "3"])}, schema[0])


@dataclass
class Field:
    kind: type
    name: str = ""

    def check(self, value: Any) -> bool:
        return isinstance(value, self.kind)


field = Field(int, "n")
print(field, field.check(5), field.check("a"), field.kind("7"), field == Field(int, "n"), field == Field(str, "n"))


class Kept:
    def __get__(self, thing: Any, owner: type) -> str:
        return owner.__name__


class Owner:
    kept = Kept()


print(Owner.kept, Owner().kept)
kept = type(number)
print(kept, type(None), kept is int)
own: list[type] = [Unit, Small]
print(own, own[1](4).size, isinstance(Unit(), own[1]))


def fail(kind: type[Exception], text: str) -> None:
    raise kind(text)


for error_kind in (ValueError, KeyError):
    try:
        fail(error_kind, "wrong")
    except (ValueError, KeyError) as error:
        print(repr(error))
