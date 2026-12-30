"""Names of types that are variables somewhere else."""

Pair = tuple[int, int]
Row = list[int]


def f(Pair: int) -> int:
    Row = Pair + 1
    return Row


def g() -> int:
    total = 0
    for Pair in range(3):
        total += Pair
    return total


print(f(3), g(), [Row for Row in range(3)])


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> "Stack[T]":
        self.items.append(item)
        return self


rows = [list[int]() for _ in range(3)]
rows[0].append(1)
print(rows, [len(x) for x in [dict[str, int]() for _ in range(2)]])
print([Stack[int]().push(i).items for i in range(3) if len(set[str]()) == 0])
names = [(list[str](), dict[str, float]()) for _ in range(2) if len(list[float]()) == 0]
names[1][0].append("a")
print(names)
