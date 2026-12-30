"""Loops over tuples that are put together from others, where some parts are `None`."""


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return f"Point({self.x})"


def give(number: int) -> tuple[int, str]:
    return number, "b"


pair = (Point(1), "a")

for one in (*(1, "a"), None):
    print(one)
for one in (3, "b") + (None,):
    print(one)
for one in (*give(2), None, *give(4)):
    print(one)
for one in (None,) + give(5) + (None,):
    print(one)
for part in (*pair, None, *pair):
    print(part)
for part in pair + (None,) + pair:
    print(part)
for one in (*(), None, 1, "a") + ():
    print(one)
for number, part in enumerate((*pair, None)):
    print(number, part)
for left, right in zip((*pair, None), (None, *pair)):
    print(left, right)

print(give(3) + (None,), (None,) + give(4))
print([*give(1), None], list(pair + (None,)))
print([one is None for one in (*pair, None)])
print(None in (*pair, None), max(len(str(one)) for one in pair + (None,)))
print(dict.fromkeys(("a", 1) + (None,), 0), len({*("a", 1), None}))

typed: tuple[int | None, str, int | str | None] = (1, "b") + (None,)
another: tuple[int | None, str, int | str | None] = (*(None, "b"), None)
for one in typed + another:
    print(one)
