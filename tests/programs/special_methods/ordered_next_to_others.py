"""`sorted`, `min` and `max` with only `__lt__` or only `__gt__`, for objects that are also in unions."""


class T:
    def __init__(self, x: int) -> None:
        self.x = x

    def __lt__(self, other: "T") -> bool:
        return self.x < other.x

    def __repr__(self) -> str:
        return f"T({self.x})"


class U:
    def __init__(self, x: str) -> None:
        self.x = x

    def __gt__(self, other: "U") -> bool:
        return self.x > other.x

    def __repr__(self) -> str:
        return f"U({self.x})"


class V(U):
    pass


both: list[T | U] = [T(1), U("a")]
ts = [T(3), T(1), T(2)]
us = [U("b"), V("a"), U("c")]
print(sorted(ts), max(ts), min(us), max(us), sorted(us), both, [(1, T(2)), (1, T(1))] > [(1, T(2)), (1, T(1))])
print(sorted([(1, T(2)), (1, T(1))]), sorted([[U("z")], [U("y")]]))
