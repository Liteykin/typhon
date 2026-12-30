"""A type parameter can stand for any number of types: `*Ts`."""


from collections.abc import Callable


def give_back[*Ts](*args: *Ts) -> tuple[*Ts]:
    return args


def later[*Ts, R](do: Callable[[*Ts], R], *args: *Ts) -> Callable[[], R]:
    def run() -> R:
        return do(*args)

    return run


def first[T, *Ts](items: tuple[T, *Ts]) -> T:
    return items[0]


def rest[T, *Ts](items: tuple[T, *Ts]) -> tuple[*Ts]:
    return items[1:]


def add[T, *Ts](item: T, items: tuple[*Ts]) -> tuple[T, *Ts]:
    return (item, *items)


def join(n: int, text: str) -> str:
    return text * n


class Table[Key, *Columns]:
    def __init__(self, key: Key, *columns: *Columns) -> None:
        self.key = key
        self.columns = columns

    def row(self) -> tuple[Key, *Columns]:
        return (self.key, *self.columns)


print(give_back(1, "a"))
print(give_back())
print(give_back(1.5, [1, 2], None))
print(later(join, 3, "ab")())
print(later(lambda a, b: a + len(b), 3, "ab")())
print(first((1, "a", 2.0)), rest((1, "a", 2.0)), add(True, ("x", 3)))
table = Table("k", 1, 2.5)
print(table.row(), table.columns)
named: Table[str, int, bool] = Table("x", 3, True)
print(named.row())
both = (4, "z")
print(join(*both), later(join, *both)())
