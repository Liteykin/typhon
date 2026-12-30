"""`==` between objects of one generic class with different types in it."""


class Stack[T]:
    def __init__(self, *items: T) -> None:
        self.items = list(items)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Stack):
            return NotImplemented
        return self.items == other.items


class Pair[A, B]:
    def __init__(self, first: A, second: B) -> None:
        self.first = first
        self.second = second

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Pair):
            return self.first == other.first and self.second == other.second
        return False


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Box) and str(self.item) == str(other.item)


def same(a: object, b: object) -> bool:
    return a == b


print(Stack(1, 2) == Stack(1.0, 2.0), Stack(1) == Stack("a"), Stack("a") != Stack("a"), Stack[int]() == Stack[str]())
print(Pair(1, "a") == Pair(1.0, "a"), Pair(1, "a") == Pair("a", 1), Pair(1, 2) == Pair(1, 2))
print(Box(1) == Box("1"), Box(1) == Box(1))
print(same(Box("x"), Box("x")), same(Box("1"), Box(1)), same(1, Box(1)))
print(Box(1) in [Box("1"), Box("2")])
