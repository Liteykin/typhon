"""Names of types that are used like variables."""

type Row = list[Row] | int
print(Row)
Pair = tuple[int, int]


def show() -> tuple[int, int]:
    Pair = lambda: (1, 2)
    return Pair()
