"""`max` and `min` with arguments from a list, a key, and own objects that can be compared."""


class Weight:
    def __init__(self, x: int) -> None:
        self.x = x

    def __lt__(self, other: "Weight") -> bool:
        return self.x < other.x

    def __gt__(self, other: "Weight") -> bool:
        return self.x > other.x


class Heavy(Weight): ...


def smallest(xs: list[int], more: int) -> int:
    return max(*xs, more, key=lambda x: -x)


print(smallest([3, 1, 2], 5))
print(max(Weight(1), Heavy(3), Weight(2)).x, min([Heavy(1), Weight(0)]).x)
