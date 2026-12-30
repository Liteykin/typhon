"""Bases whose types depend on those of the class."""
import sys
from collections.abc import Iterator
from typing import Generic, TypeVar

T = TypeVar("T")
K = TypeVar("K")


class Repo(Generic[T]):
    def __init__(self) -> None:
        super().__init__()
        self.items: list[T] = []

    def add(self, item: T) -> T:
        self.items.append(item)
        return item

    def last(self) -> T:
        return self.items[-1]


class Named:
    def __init__(self) -> None:
        super().__init__()
        self.name = "name"

    def shown(self) -> str:
        return f"<{self.name} of {type(self).__name__}>"


class Keyed(Generic[K]):
    keys: list[K]

    def note(self, key: K) -> int:
        self.keys.append(key)
        return len(self.keys)


class NamedRepo(Named, Repo[T]):
    def show(self) -> str:
        return self.shown() + repr(self.items) + str(self.last())


class Table(Named, Keyed[str], Repo[T], Generic[T, K]):
    def __init__(self, key: K) -> None:
        super().__init__()
        self.keys = []
        self.key = key

    def both(self) -> tuple[K, T]:
        return self.key, self.last()


class Pairs(Named, Repo[tuple[T, K]], Generic[K, T]):
    def swapped(self) -> list[tuple[K, T]]:
        return [(b, a) for a, b in self.items]


class Sized:
    def size(self) -> int:
        return 7


class Deep(NamedRepo[list[K]], Sized, Generic[K]):
    def flat(self) -> list[K]:
        return [item for items in self.items for item in items]


class Mid(Sized, NamedRepo[T]):
    pass


class Bottom(Mid[float], Keyed[bool]):
    def __init__(self) -> None:
        super().__init__()
        self.keys = []


class New[A, B](Named, Repo[A], Keyed[B]):
    def __init__(self) -> None:
        super().__init__()
        self.keys: list[B] = []

    def each(self) -> Iterator[tuple[A, B]]:
        yield from zip(self.items, self.keys)


n = len(sys.argv)
numbers, words = NamedRepo[int](), NamedRepo[str]()
print(numbers.add(n) + 1, words.add("w") + "!", numbers.show(), words.show())
table = Table[float, str]("k")
table.add(1.5)
print(table.both(), table.note("a"), table.note("b"), table.keys, table.shown())
pairs = Pairs[str, int]()
pairs.add((n, "one"))
print(pairs.swapped(), pairs.shown())
deep = Deep[int]()
deep.add([1, 2])
deep.add([3, n])
print(deep.flat(), deep.size(), deep.show())
mid = Mid[str]()
mid.add("m")
print(mid.show(), mid.size())
bottom = Bottom()
bottom.add(2.5)
print(bottom.show(), bottom.note(True), bottom.size(), isinstance(bottom, NamedRepo), isinstance(bottom, Keyed))
new = New[int, str]()
new.add(4)
new.note("four")
print(list(new.each()), new.shown())


def drain(repo: Repo[int]) -> int:
    return sum(repo.items) + repo.last()


print(drain(numbers), drain(new))
for named in (numbers, words, table, deep, mid):
    print(named.shown(), isinstance(named, Named))
