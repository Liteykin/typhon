"""An `__eq__` that looks into the only kind of tuple or list that a program compares it with."""


class Size:
    def __init__(self, count: int) -> None:
        self.count = count

    def fits(self, other: object) -> bool:
        return isinstance(other, tuple) and len([part for part in other]) == self.count

    def __eq__(self, other: object) -> bool:
        return self.fits(other)


class Total:
    def __init__(self, total: float) -> None:
        self.total = total

    def __eq__(self, other: object) -> bool:
        if isinstance(other, list):
            for part in other:
                print("part", part)
            return len([part for part in other if part == self.total]) == 1
        return False


print((0.5, 1) == Size(2), Size(3) == (0.5, 1), Size(2) != (1, 0.5))
print([1.5, 2.5] == Total(2.5), Total(3.5) == [1.5, 2.5])
