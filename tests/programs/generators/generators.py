"""Generators and iterators in all the places where something goes over them."""

from collections.abc import Generator, Iterable, Iterator


def count(n: int) -> Iterator[int]:
    i = 0
    while i < n:
        yield i
        i += 1


def evens(items: list[int]) -> Iterator[int]:
    for item in items:
        if item % 2 == 0:
            yield item


def twice(n: int) -> Iterator[int]:
    for x in count(n):
        yield x
        yield x * 10


def chained(a: list[str], b: list[str]) -> Generator[str, None, None]:
    yield from a
    yield "-"
    yield from b


def pairs(n: int) -> Iterator[tuple[int, str]]:
    for i in range(n):
        yield i, str(i) * i


def until(limit: int) -> Iterator[int]:
    a, b = 0, 1
    while True:
        if a > limit:
            return
        yield a
        a, b = b, a + b


def passes(items: list[int]) -> Iterable[int]:
    return (x + 1 for x in items)


def straight(items: list[int]) -> Iterator[int]:
    return iter(items)


class Countdown:
    def __init__(self, start: int) -> None:
        self.now = start

    def __iter__(self) -> "Countdown":
        return self

    def __next__(self) -> int:
        if self.now <= 0:
            raise StopIteration
        self.now -= 1
        return self.now + 1


class Tree:
    def __init__(self, value: int) -> None:
        self.value = value
        self.children: list[Tree] = []

    def __iter__(self) -> Iterator[int]:
        yield self.value
        for child in self.children:
            yield child.value

    def named(self, prefix: str) -> Iterator[str]:
        for child in self.children:
            yield f"{prefix}{child.value}"


def main() -> None:
    for i in count(3):
        print("count", i)
    print(list(count(5)), sum(count(10)), max(evens([1, 4, 6, 3])), sorted(evens([8, 2, 5])))
    print([x * 2 for x in twice(3)], {x for x in count(2)}, {k: v for k, v in pairs(3)})
    print(" ".join(chained(["a", "b"], ["c"])))
    for i, text in pairs(4):
        if i == 1:
            continue
        print(i, repr(text))
    else:
        print("all")
    for x in until(50):
        if x > 20:
            print("over", x)
            break
    else:
        print("never")
    print(list(until(100)))
    total = 0
    for a in count(4):
        for b in twice(a):
            total += a * b
            if total > 60:
                break
        else:
            total += 1000
    print(total)
    print(list(passes([1, 2])), list(straight([5, 6])), any(x > 3 for x in count(9)), all(x < 3 for x in count(9)))
    for n in Countdown(3):
        print("down", n)
    print(sum(Countdown(4)), list(Countdown(2)))
    tree = Tree(1)
    tree.children.append(Tree(2))
    tree.children.append(Tree(3))
    for value in tree:
        print("tree", value)
    print(sum(tree), ",".join(tree.named("n")), [v for v in tree if v != 2])
    print(next(count(3)), next(evens([1, 3]), -1), next(iter([7, 8])), next((x for x in [1, 2, 3] if x > 1), None))
    down = Countdown(2)
    print(next(down), next(down))
    for index, x in enumerate(count(3), 1):
        print(index, x)
    for x in (y * y for y in count(4) if y != 2):
        print("square", x)


main()
