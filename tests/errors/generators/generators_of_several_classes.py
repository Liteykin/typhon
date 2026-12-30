"""A loop over what a method of one of several classes gives needs one kind of code."""

from collections.abc import Iterator


class Tree:
    def __init__(self, below: list["Tree"]) -> None:
        self.below = below

    def each(self) -> Iterator[int]:
        yield 1
        for tree in self.below:
            for number in tree.each():
                yield number


class Leaf(Tree):
    def each(self) -> Iterator[int]:
        yield 2


def show(tree: Tree | None, either: Tree | list[int]) -> None:
    for number in tree.each():
        print(number)
    for number in either.each():
        print(number)
    print(list(tree.each())[0], sum(tree.each()), next(tree.each()), iter(tree))


show(Leaf([]), [1])
