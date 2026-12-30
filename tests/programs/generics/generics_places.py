"""What the place of a call says about functions between its brackets, defaults of any type, and
functions inside of generic ones.
"""

from collections.abc import Callable, Iterable, Sequence


def make[T](factory: Callable[[], T]) -> T:
    return factory()


words: set[str] = make(set)
words.add("a")
table: dict[int, set[str]] = make(lambda: {})
table[1] = words
deep: dict[int, str] = make(lambda: make(lambda: {}))
deep[2] = "two"
print(words, table, deep)


class Box[T]:
    def __init__(self, make: Callable[[], T]) -> None:
        self.make = make


lists: Box[list[str]] = Box(list)
boxes: Box[Box[int]] = Box(lambda: Box(lambda: 7))
print(lists.make() + ["b"], boxes.make().make())


class Bag[T]:
    def __init__(self, items: Iterable[T] = (), more: Sequence[T] = ()) -> None:
        self.items: list[T] = [*items, *more]

    def with_all(self, items: Iterable[T] = ()) -> list[T]:
        return self.items + list(items)


names: Bag[str] = Bag(["a"])
numbers: Bag[int] = Bag(more=(1, 2))
nothing: Bag[bool] = Bag()
print(names.with_all("bc"), numbers.with_all([3]), numbers.with_all(), nothing.with_all())


def same_as_first[T](items: list[T]) -> list[T]:
    def is_same(a: T, b: T) -> bool:
        return a == b

    return [item for item in items if is_same(item, items[0])]


print(same_as_first([1, 2, 1]), same_as_first(["a"]), same_as_first([1.5, 1.5]))
