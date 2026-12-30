"""Objects of an own class in the places where Python works with numbers."""


class Size:
    def __init__(self, count: int) -> None:
        self.count = count

    def __pow__(self, power: int) -> "Size":
        return Size(self.count**power)

    def __rpow__(self, base: int) -> "Size":
        return Size(base**self.count)

    def __ipow__(self, power: int) -> "Size":
        self.count **= power
        return self

    def __neg__(self) -> "Size":
        return Size(-self.count)

    def __index__(self) -> int:
        return self.count

    def __round__(self, digits: int = 0) -> int:
        return self.count + digits

    def __divmod__(self, other: "Size") -> tuple[int, int]:
        return self.count, other.count

    def __hash__(self) -> int:
        return self.count

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Size) and self.count == other.count


two = Size(2)
print((two**3).count, pow(two, 3).count, (2**two).count, pow(3, two).count, (-two).count)
same = two
two **= 3
print(two.count, same is two)
print([5, 6, 7][Size(1)], range(Size(3)), hex(Size(255)), bin(Size(5)), "ab" * Size(2))
print(round(Size(1)), round(Size(1), 2), divmod(Size(1), Size(2)))
print(two.__neg__().count, two.__index__(), two.__eq__(Size(8)), two.__hash__(), {Size(1): "one"}[Size(1)])
