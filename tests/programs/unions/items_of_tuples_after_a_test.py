"""What a test of an item says about it, if there are tuples of several forms."""

type Pair = tuple[int, str] | tuple[str, str] | tuple[None, int]
type Row = tuple[int | str, ...] | tuple[float, str]


class Holder:
    def __init__(self, pair: Pair, row: Row) -> None:
        self.pair = pair
        self.row = row


def pick(n: int) -> Holder:
    if n == 0:
        return Holder((1, "one"), (1, "b", 3))
    if n == 1:
        return Holder(("two", "2"), ("c",))
    return Holder((None, 3), (2.5, "d"))


def first(pair: Pair) -> str:
    if isinstance(pair[0], str):
        return pair[0].upper()
    if pair[0] is None:
        nothing: int | None = pair[0]
        return f"nothing, but {nothing} and {pair[0]}"
    return f"{pair[0] + 1} and {pair[-1]}"


def last(pair: Pair) -> str:
    return pair[1].upper() if isinstance(pair[1], str) else str(pair[1] * 2)


def start(row: Row) -> str:
    if isinstance(row[0], str):
        return row[0] * 2
    if isinstance(row[0], float):
        return f"{row[0] / 2}"
    return f"{row[0] + 1}"


for n in range(3):
    holder = pick(n)
    print(first(holder.pair), last(holder.pair), start(holder.row))
    if isinstance(holder.pair[0], str) and isinstance(holder.row[0], str):
        print(holder.pair[0] + holder.row[0])
    if holder.pair[0] is not None and not isinstance(holder.pair[0], str):
        print(holder.pair[0] + 1)
