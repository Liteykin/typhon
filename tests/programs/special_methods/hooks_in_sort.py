"""An `__lt__` that raises in the middle of `sorted`, or doesn't."""


class V:
    def __init__(self, n: list[int]) -> None:
        self.n = n

    def __lt__(self, other: "V") -> bool:
        return self.n[0] < other.n[1]


def order(vs: list[V]) -> list[V]:
    return sorted(vs)


print(len(order([V([1, 2]), V([0, 1])])))
print(len(order([V([1, 2]), V([0])])))
