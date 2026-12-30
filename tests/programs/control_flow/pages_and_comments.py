"""Form feeds between functions, and comments inside of types that go over several lines."""


def one() -> int:
    return 1


def two() -> int:
    return 2


type Pair = tuple[  # the first ]
    int,  # and (the second
    str,
]
type Tree = (  # anything ]
    int | str | list[Tree] | dict[str, Tree]
)

pair: Pair = (1, "a")
tree: Tree = [1, "a", {"b": [2]}]
print(one(), two(), pair, tree)

type Row = list[int]  # rows (of numbers
Rows = list[Row]  # more ] of them
rows: Rows = [[1], [2, 3]]
print(rows)
