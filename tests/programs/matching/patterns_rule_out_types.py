"""After a pattern for several parts didn't fit, a value isn't any of the types it always fits."""


def pair(v: tuple[int, str] | str) -> str:
    match v:
        case (x, y):
            return f"{x} and {y}"
        case str():
            return v.upper()


def items(v: list[int] | int | None) -> str:
    match v:
        case [*rest]:
            return f"{len(rest)} items"
        case int():
            return f"the number {v + 1}"
        case None:
            return "nothing"


def lengths(v: list[int] | str) -> str:
    match v:
        case []:
            return "empty"
        case [first]:
            return f"only {first}"
        case [first, *rest, last]:
            return f"{first} to {last} with {len(rest)} between"
        case text:
            return text.title()


def entries(v: dict[str, int] | tuple[int, int] | float) -> str:
    match v:
        case {"a": a, "b": b}:
            return f"a {a}, b {b}"
        case {}:
            return f"others: {list(v)}"
        case (a, b):
            return f"a pair of {a + b}"
        case _:
            return f"{v:.2f}"


def twice(v: int | list[int] | None) -> str:
    match v:
        case int(number):
            return f"{number}"
        case list():
            return f"{len(v)}"
        case None:
            return "none"


print(pair((1, "a")), pair("text"))
print(items([1, 2]), items([]), items(4), items(None), sep=", ")
print(lengths([]), lengths([7]), lengths([1, 2, 3, 4]), lengths("ab cd"), sep=", ")
print(entries({"a": 1, "b": 2}), entries({"c": 1}), entries({}), entries((3, 4)), entries(2.5), sep=", ")
print(twice(3), twice([1]), twice(None))
