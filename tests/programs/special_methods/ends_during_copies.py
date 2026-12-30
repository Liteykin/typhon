"""An object in a circle can go away whenever a copy is made, and change what is being copied."""
import copy
import pickle
from collections.abc import Callable

numbers: list[int] = []
names: dict[str, int] = {}
some: set[int] = set()


class Ring:
    """Its end gives everything new contents, in other places in memory."""

    def __init__(self) -> None:
        self.me = self

    def __del__(self) -> None:
        fill()


def fill() -> None:
    count = {40: 300, 300: 170, 170: 40}.get(len(numbers), 40)
    numbers.clear()
    numbers.extend(range(count))
    names.clear()
    names.update({f"n{i}": i for i in range(count)})
    some.clear()
    some.update(range(count))


def is_whole(all: list[int]) -> bool:
    return len(all) in (40, 300, 170) and all == list(range(len(all)))


def in_two_halves(all: list[int]) -> bool:
    half = len(all) // 2
    return is_whole(all[:half]) and is_whole(all[half:])


COPIES: dict[str, Callable[[], bool]] = {
    "slice": lambda: is_whole(numbers[:]),
    "steps": lambda: numbers[::-2] in (list(range(39, 0, -2)), list(range(299, 0, -2)), list(range(169, 0, -2))),
    "copy": lambda: is_whole(numbers.copy()),
    "list": lambda: is_whole(list(numbers)),
    "keys": lambda: is_whole(list({n: n for n in numbers})),
    "list of a set": lambda: is_whole(sorted([*some])),
    "list of values": lambda: is_whole(list(names.values())),
    "list of keys": lambda: list(names)[-1] in ("n39", "n299", "n169"),
    "list of items": lambda: list(names.items())[-1] in (("n39", 39), ("n299", 299), ("n169", 169)),
    "sorted set": lambda: is_whole(sorted(some)),
    "sorted list of a set": lambda: is_whole(sorted(list(some))),
    "reversed": lambda: is_whole(list(reversed(numbers))[::-1]),
    "tuple of a set": lambda: list(tuple(some))[-1] in (39, 299, 169),
    "mapped": lambda: is_whole(list(map(abs, numbers))),
    "zip": lambda: is_whole([a for a, _ in zip(numbers, numbers)]),
    "sum": lambda: in_two_halves(numbers + numbers),
    "product": lambda: in_two_halves(numbers * 2),
    "tuple": lambda: is_whole(list(tuple(numbers))),
    "unpacked": lambda: in_two_halves([*numbers, *numbers]),
    "sorted": lambda: is_whole(sorted(numbers, reverse=True)[::-1]),
    "comprehension": lambda: is_whole([n for n in numbers]),
    "dict": lambda: is_whole(list(dict(names).values())),
    "copy of a dict": lambda: is_whole(list(names.copy().values())),
    "merged": lambda: is_whole(list((names | names).values())),
    "items": lambda: is_whole([value for _, value in names.items()]),
    "set": lambda: is_whole(sorted(set(some))),
    "union": lambda: is_whole(sorted(some | some)),
    "difference": lambda: is_whole(sorted((some | {500}) - {500})),
    "shallow": lambda: is_whole(copy.copy(numbers)),
    "deep": lambda: is_whole(copy.deepcopy(numbers)),
    "pickled": lambda: is_whole(pickle.loads(pickle.dumps(numbers))),
}
fill()
for name, is_right in COPIES.items():
    found = True
    for _ in range(100):
        Ring()
        found = is_right() and found
    print(name, found)
