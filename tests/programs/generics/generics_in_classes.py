"""Generic classes below each other, some with abstract methods, and generic functions as values."""

from __future__ import annotations

from abc import ABC, abstractmethod
from collections.abc import Callable, Iterator
from dataclasses import dataclass


class Option[T]:
    def __init__(self, value: T | None) -> None:
        self.value = value

    def map[U](self, f: Callable[[T], U]) -> Option[U]:
        if self.value is None:
            return Option[U](None)
        return Option(f(self.value))

    def or_else(self, other: T) -> T:
        return other if self.value is None else self.value

    def __repr__(self) -> str:
        return "Nothing" if self.value is None else f"Some({self.value!r})"


print(Option(3).map(lambda x: x * 2).map(lambda x: f"<{x}>"))
print(Option[int](None).map(str).or_else("none"))
print(Option("abc").map(len).or_else(0) + 1)


class Container[T](ABC):
    @abstractmethod
    def get(self, index: int) -> T: ...

    @abstractmethod
    def size(self) -> int: ...

    def all(self) -> list[T]:
        return [self.get(i) for i in range(self.size())]


class Repeat[T](Container[T]):
    def __init__(self, item: T, count: int) -> None:
        self.item = item
        self.count = count

    def get(self, index: int) -> T:
        return self.item

    def size(self) -> int:
        return self.count


class Squares(Container[int]):
    def get(self, index: int) -> int:
        return index * index

    def size(self) -> int:
        return 4


def show[T](c: Container[T]) -> None:
    print(c.size(), c.all())


show(Repeat("x", 3))
show(Squares())
show(Repeat(2.5, 1))
cs: list[Container[int]] = [Squares(), Repeat(7, 2)]
for c in cs:
    print(c.all(), isinstance(c, Repeat), isinstance(c, Squares))


class Tree[K, V]:
    def __init__(self) -> None:
        self.root: TreeNode[K, V] | None = None
        self.count = 0

    def insert(self, key: K, value: V) -> None:
        self.root = self._insert(self.root, key, value)

    def _insert(self, node: TreeNode[K, V] | None, key: K, value: V) -> TreeNode[K, V]:
        if node is None:
            self.count += 1
            return TreeNode(key, value)
        if key < node.key:
            node.left = self._insert(node.left, key, value)
        elif key > node.key:
            node.right = self._insert(node.right, key, value)
        else:
            node.value = value
        return node

    def items(self) -> Iterator[tuple[K, V]]:
        stack: list[TreeNode[K, V]] = []
        node = self.root
        while stack or node is not None:
            while node is not None:
                stack.append(node)
                node = node.left
            node = stack.pop()
            yield node.key, node.value
            node = node.right

    def __contains__(self, key: K) -> bool:
        node = self.root
        while node is not None:
            if key == node.key:
                return True
            node = node.left if key < node.key else node.right
        return False


@dataclass
class TreeNode[K, V]:
    key: K
    value: V
    left: TreeNode[K, V] | None = None
    right: TreeNode[K, V] | None = None


tree = Tree[str, int]()
for i, word in enumerate("the quick brown fox jumps over the lazy dog".split()):
    tree.insert(word, i)
print(tree.count, "fox" in tree, "cat" in tree)
for key, value in tree.items():
    print(key, value, end="; ")
print()
numbers = Tree[int, list[str]]()
numbers.insert(3, ["c"])
numbers.insert(1, ["a", "b"])
print(list(numbers.items()))


def compose[A, B, C](f: Callable[[A], B], g: Callable[[B], C]) -> Callable[[A], C]:
    def both(x: A) -> C:
        return g(f(x))

    return both


def half(x: int) -> float:
    return x / 2


print(compose(half, str)(5))


def counter[T](xs: list[T]) -> dict[T, int]:
    counts: dict[T, int] = {}
    for x in xs:
        counts[x] = counts.get(x, 0) + 1
    return counts


print(counter([1, 2, 1]), counter(list("hello")), counter([(1, 2), (1, 2)]))


def fold[T, R](xs: list[T], start: R, f: Callable[[R, T], R]) -> R:
    result = start
    for x in xs:
        result = f(result, x)
    return result


print(fold([1, 2, 3], 0, lambda a, b: a + b), fold(["a", "b"], "", lambda a, b: b + a))
print(fold([1, 2, 3], "", lambda text, n: text + str(n)))


def flatten[T](xs: list[list[T]]) -> list[T]:
    return [x for inner in xs for x in inner]


print(flatten([[1], [2, 3]]), flatten([["a"], []]))


def nested[T](x: T, depth: int) -> str:
    if depth == 0:
        return repr(x)
    return nested(x, depth - 1)


print(nested("q", 3), nested(1.5, 2))
