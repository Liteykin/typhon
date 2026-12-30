"""Loops over a tuple with `None` next to parts of several types."""


class Left:
    pass


class Right:
    pass


def name(side: Left | Right | None) -> str:
    return "nothing" if side is None else type(side).__name__


def number(x: int | float | None) -> str:
    match x:
        case None:
            return "none"
        case float():
            return f"float {x}"
        case _:
            return f"int {x}"


print([name(side) for side in (Left(), Right(), None)], [name(side) for side in (None, Right(), Left(), None)])
print([number(x) for x in (1, 2.5, None)])
for word in ("a", 1, None, b"c"):
    print(word)
for pair in ((1, "a"), None, [2]):
    print(pair)
for only in (None, None):
    print(only)
for thing in (None, [], 1):
    print(thing)
for mixed in (None, [[]], b"a", 2):
    print(mixed)
print([str(thing) for thing in (1, "b", None, 2.5) if thing != 1])
