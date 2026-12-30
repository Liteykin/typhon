"""Values in a list where only some classes have an order, or none that fits."""


class Plain:
    def __init__(self, x: int) -> None:
        self.x = x


class Ordered(Plain):
    def __lt__(self, other: Plain) -> bool:
        return self.x > other.x


class Other(Plain):
    pass


items: list[Plain] = [Ordered(1), Other(2)]
print([one.x for one in sorted(items)])
print(max(items).x, min(Plain(1), Plain(2)).x)
items.sort()
print(Plain(1) < Plain(2), Ordered(1) < Plain(2))
pairs = [(1, Plain(1)), (1, Plain(2))]
pairs.sort()
print(sorted({"a": Plain(1)}.items()))
