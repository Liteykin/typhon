"""Methods that a class below another one has instead of those of the built-in type."""

from collections import Counter, OrderedDict, defaultdict
from collections.abc import Callable, ItemsView, Iterator, KeysView, ValuesView


class Dictionary(dict[str, int]):
    def show(self) -> None:
        print(list(self.items()), len(self.keys()), 7 in self.values(), self.get("a", 3))
        for key, value in self.items():
            print(key, value)


class Views(Dictionary):
    def items(self) -> ItemsView[str, int]:
        return {"own": 7, "two": 8}.items()

    def keys(self) -> KeysView[str]:
        return {"own": 7, "two": 8}.keys()

    def values(self) -> ValuesView[int]:
        return {"own": 7, "two": 8}.values()


class Lists(Dictionary):
    def items(self) -> list[tuple[str, int]]:
        return [("first", 1), ("last", 2)]

    def keys(self) -> list[str]:
        return ["first", "last"]

    def values(self) -> list[int]:
        return [1, 2]

    def get(self, key: str, default: int = 0, /) -> int:
        return -default


class Further(Views):
    pass


class Furthest(Further):
    def items(self) -> ItemsView[str, int]:
        return {"far": 9}.items()


class Turned(Dictionary):
    def __iter__(self) -> Iterator[str]:
        yield "it"

    def __reversed__(self) -> Iterator[str]:
        yield "ti"


def over(d: Dictionary) -> None:
    for key, value in d.items():
        print(key, value)
    for key in d.keys():
        print(key)
    for value in d.values():
        print(value)
    print(list(d.items()), list(d.keys()), list(d.values()), sorted(d.items()), dict(d.items()))
    print(len(d.items()), len(d.keys()), len(d.values()), sum(d.values()), max(d.keys()))
    print(("own", 7) in d.items(), "own" in d.keys(), 7 in d.values(), 7 not in d.values())
    print([key for key, _ in d.items()], {value for value in d.values()}, [*d.keys()])
    kept = d.items()
    print(len(kept), list(kept), d.get("a", 3), d.get("b", 4))


def backwards(d: Dictionary) -> None:
    if isinstance(d, Views):
        return
    print(list(reversed(d.items())), list(reversed(d.keys())), list(reversed(d.values())))
    for key, value in reversed(d.items()):
        print(key, value)
    print(list(d), list(reversed(d)), [key for key in d])
    kept = reversed(d.keys())
    print(next(kept), list(kept))


every: list[Dictionary] = [Dictionary(a=1, b=7), Views(a=1), Lists(a=1), Further(a=1), Furthest(a=1), Turned(a=1, b=2)]
for one in every:
    over(one)
    backwards(one)
    one.show()


class Ordered(OrderedDict[str, int]):
    pass


class OwnOrdered(Ordered):
    def items(self) -> list[tuple[str, int]]:
        return [("ordered", 0), ("own", 7)]

    def move_to_end(self, key: str, last: bool = True) -> None:
        print("stays", key, last)


class Counted(Counter[str]):
    pass


class OwnCounted(Counted):
    def values(self) -> list[int]:
        return [5, 6]

    def most_common(self, n: int | None = None) -> list[tuple[str, int]]:
        return [("rare", 0)]


class Default(defaultdict[str, int]):
    pass


class OwnDefault(Default):
    def keys(self) -> list[str]:
        return ["default", "own"]


def ordered(d: Ordered) -> None:
    print(list(d.items()), list(reversed(d.items())), len(d.items()), ("own", 7) in d.items())
    d.move_to_end("a")
    d.move_to_end("b", last=False)
    print(list(d))


def counted(c: Counted) -> None:
    print(list(c.values()), list(reversed(c.values())), len(c.values()), 5 in c.values(), c.most_common(1))


def default(d: Default) -> None:
    print(list(d.keys()), list(reversed(d.keys())), len(d.keys()), "own" in d.keys())


def either(d: Dictionary | Ordered) -> None:
    print(list(d.items()), len(d.items()), ("own", 7) in d.items())
    for key, value in d.items():
        print(key, value)


for o in (Ordered(a=1, b=2), OwnOrdered(a=1, b=2)):
    ordered(o)
    either(o)
for c in (Counted("aab"), OwnCounted("aab")):
    counted(c)
for made in (Default, OwnDefault):
    filled = made(int)
    filled["x"] += 1
    default(filled)
either(Views(a=1))
either(Dictionary(a=1))


class Numbers(list[int]):
    pass


class OwnNumbers(Numbers):
    def append(self, value: int, /) -> None:
        super().append(value * 10)

    def pop(self, place: int = -1, /) -> int:
        return 42

    def sort(self, *, key: Callable[[int], int] | None = None, reverse: bool = False) -> None:
        print("not sorted", reverse)


class Word(str):
    pass


class Loud(Word):
    def upper(self) -> str:
        return "LOUD"

    def split(self, sep: str | None = None, maxsplit: int = -1) -> list[str]:
        return ["one", "piece"]


class Marked(set[int]):
    pass


class Doubled(Marked):
    def add(self, value: int, /) -> None:
        super().add(value * 2)


def others(numbers: Numbers, word: Word, marked: Marked) -> None:
    numbers.append(3)
    numbers.sort(reverse=True)
    print(numbers.pop(), numbers.pop(0), numbers)
    print(word.upper(), word.split(), word.split("b", maxsplit=1), word.lower())
    marked.add(5)
    print(marked)


def text_or_own(text: Loud | str) -> None:
    print(text.upper(), text.lower(), text.split())


others(Numbers([1, 2, 9]), Word("a b"), Marked())
others(OwnNumbers([1, 2, 9]), Loud("a b"), Doubled())
text_or_own("a b")
text_or_own(Loud("a b"))


class Box:
    def __init__(self, held: Dictionary) -> None:
        self.held = held

    def change(self) -> None:
        self.held = Views(a=1)

    def show(self) -> None:
        if not isinstance(self.held, Views):
            print(list(self.held.items()))
            self.change()
            print(list(self.held.items()))


def changed(d: Dictionary, then: Dictionary) -> None:
    if isinstance(d, Views) or isinstance(d, Lists):
        return
    for _ in range(2):
        print(list(d.items()), d.get("a", 3))
        d = then


Box(Dictionary(a=1)).show()
changed(Dictionary(a=1), Views(a=1))
changed(Dictionary(a=1), Lists(a=1))


class Sorted(Numbers):
    def sort(self, *, key: object = None, reverse: bool = False) -> None:
        print("own sort", key is None, reverse)


def by_size(numbers: Numbers) -> None:
    if isinstance(numbers, Sorted):
        numbers.sort()
    elif not isinstance(numbers, OwnNumbers):
        numbers.sort(key=lambda number: -number)
    print(numbers)


by_size(Numbers([1, 3, 2]))
by_size(Sorted([1, 3, 2]))
last: Numbers = Numbers([1, 3, 2])
for _ in range(2):
    if isinstance(last, OwnNumbers | Sorted):
        last.sort(reverse=True)
    else:
        last.sort(key=lambda number: -number)
    print(last)
    last = Sorted(list(last))
