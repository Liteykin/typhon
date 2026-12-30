"""`super(Class, object)` for another object than the one of the method, and in functions inside of a method."""

from collections.abc import Callable


class A:
    def name(self) -> str:
        return "A"

    def who(self) -> str:
        return "who " + self.name()

    @property
    def size(self) -> str:
        return "size " + self.name()


class B(A):
    def name(self) -> str:
        return "B"

    def who(self) -> str:
        return "own " + self.name()

    @property
    def size(self) -> str:
        return "own size " + self.name()

    def by(self, other: "B") -> str:
        return super(B, other).who() + ", " + super(B, other).size

    def moved(self, other: "B") -> str:
        self = other
        return super().who() + ", " + super().size

    def inside(self) -> list[str]:
        def inner(more: str) -> str:
            return super(B, self).who() + more

        by_lambda = lambda: super(B, self).size
        deeper: Callable[[], Callable[[], str]] = lambda: lambda: super(B, self).who() + "?"
        return [inner("!"), by_lambda(), deeper()(), *[super(B, self).who() for _ in range(2)]]


class C(B):
    def name(self) -> str:
        return "C"

    def by(self, other: B) -> str:
        return "C.by"

    def moved(self, other: B) -> str:
        return "C.moved"


def of(b: B) -> str:
    return super(B, b).who() + ", " + super(B, b).size


things: list[B] = [B(), C(), B()]
for one in things:
    print(one.name(), of(one), one.inside())
    for other in things:
        print("  ", other.by(one), "/", other.moved(one))
print(super(B, things[1]).who(), super(B, C()).size)


# Of a class with a built-in base


class Stack(list[int]):
    def append(self, item: int) -> None:
        super().append(item * 10)

    def plain(self, other: "Stack", item: int) -> int:
        super(Stack, other).append(item)
        later = lambda: super(Stack, self).append(item + 1)
        later()
        return super(Stack, other).__len__()


class Names(dict[str, int]):
    def __getitem__(self, key: str) -> int:
        return super().__getitem__(key) + 1

    def of(self, other: "Names", key: str) -> tuple[int, int]:
        return super(Names, other).__getitem__(key), super().__getitem__(key)


left, right = Stack(), Stack([5])
left.append(1)
print(left.plain(right, 2), left, right)
print(Names(a=1).of(Names(a=7), "a"))
