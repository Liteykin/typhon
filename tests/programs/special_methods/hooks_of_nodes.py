"""A set of nodes that are all equal and have the same hash."""


class T1:
    def __init__(self, a0: int, nx: "T1 | None") -> None:
        self.a0 = a0
        self.nx: T1 | None = nx

    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return 1


def main() -> None:
    v1: list[T1] = [T1(1, None)]
    s1_1 = set(v1)
    print(len(s1_1))


main()
