"""Objects in lists whose `__eq__` returns `NotImplemented` for others."""




class E(int):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, E) and int(self) == int(other)

    def __hash__(self) -> int:
        return 1


class D(int):
    def __eq__(self, other: object) -> bool:
        if isinstance(other, D):
            return int(self) == int(other)
        return NotImplemented

    def __hash__(self) -> int:
        return 1


print(D(1) in [1, 2], 1 in [D(1)], [1, 2].index(D(2)), [D(1)].count(1))
