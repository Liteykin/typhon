"""A `Counter` takes the counts of each kind of dictionary, and not only its keys."""

from collections import Counter, OrderedDict, UserDict, defaultdict
from collections.abc import Iterator
from typing import Any


class Stock(Counter[str]):
    pass


class Shelf(defaultdict[str, int]):
    pass


class Queue(OrderedDict[str, int]):
    pass


class Row(dict[str, int]):
    pass


class Doubled(UserDict[str, int]):
    def __getitem__(self, key: str) -> int:
        return self.data[key] * 2


class Basket:
    """Only something to go over, whatever its methods are called."""

    def __init__(self, inside: dict[str, int]) -> None:
        self._items = inside

    def __iter__(self) -> Iterator[str]:
        yield from self._items

    def __getitem__(self, key: str) -> int:
        return self._items[key]

    def _kept(self) -> dict[str, int]:
        return self._items


seen: defaultdict[str, int] = defaultdict(int)
seen["a"] += 3
order: OrderedDict[str, int] = OrderedDict()
order["b"] = -4
plain: UserDict[str, int] = UserDict({"c": 5})
stock = Stock("dd")
shelf = Shelf(int)
shelf["e"] += 6
queue = Queue()
queue["f"] = 7
row = Row()
row["g"] = 8
doubled = Doubled({"h": 9})
basket = Basket({"i": 10})

print(Counter(seen), Counter(order), Counter(plain), Counter(stock), Counter(shelf))
print(Counter(queue), Counter(row), Counter(doubled), Counter(basket))
print(Stock(seen), Stock(order), Stock(plain), Stock(stock), Stock(shelf))
print(Stock(queue), Stock(row), Stock(doubled), Stock(basket), Stock(Counter("jj")))

total: Counter[str] = Counter()
mine = Stock("a")
for _ in range(2):
    total.update(seen)
    total.update(order)
    total.update(plain)
    total.update(stock)
    total.update(shelf)
    total.update(queue)
    total.update(row)
    total.update(doubled)
    total.update(basket)
    mine.update(seen)
    mine.update(order)
    mine.update(plain)
    mine.update(stock)
    mine.update(shelf)
    mine.update(queue)
    mine.update(row)
    mine.update(doubled)
    mine.update(basket)
print(total, total.most_common(2), total.total())
print(mine, mine.most_common(2), mine.total())
for _ in range(3):
    total.subtract(seen)
    total.subtract(order)
    total.subtract(plain)
    total.subtract(stock)
    total.subtract(shelf)
    total.subtract(queue)
    total.subtract(row)
    total.subtract(doubled)
    total.subtract(basket)
    mine.subtract(seen)
    mine.subtract(order)
    mine.subtract(plain)
    mine.subtract(stock)
    mine.subtract(shelf)
    mine.subtract(queue)
    mine.subtract(row)
    mine.subtract(doubled)
    mine.subtract(basket)
print(total, +total, -total)
print(mine, mine.most_common(1))

# What the dictionary does later doesn't matter, and a `defaultdict` gets no keys from it.
copied = Counter(seen)
seen["a"] = 100
copied["z"] += 1
print(copied, seen, len(seen), "z" in seen)
copied += Counter(seen)
copied += Counter(order)
print(copied, copied == Counter({"a": 103, "z": 1}))

# Nothing to count.
nothing: defaultdict[str, int] = defaultdict(int)
nowhere: OrderedDict[str, int] = OrderedDict()
copied.update(nothing)
copied.update(nowhere)
copied.update({})
copied.update([])
copied.update()
copied.subtract(nothing)
copied.subtract()
print(copied, Counter(nothing), Stock(nowhere), Counter(nowhere).most_common())

# With itself.
mine.update(mine)
mine.subtract(mine)
stock.update(stock)
print(set(mine.values()), stock)

# Other keys than texts.
places: OrderedDict[tuple[int, int], int] = OrderedDict([((1, 2), 3), ((0, 0), -1)])
found = Counter(places)
found.subtract(places)
found.update([(1, 2), (1, 2)])
places.move_to_end((1, 2))
print(found, Counter(places).most_common())

# Everything else is only gone over.
words = Counter(seen.keys())
words.update(seen.keys())
words.update({"b", "b"})
words.update(name for name in order)
words.update("ab")
words.update(("c",))
print(words)

anything: Any = shelf
words.update(anything)
print(words)
