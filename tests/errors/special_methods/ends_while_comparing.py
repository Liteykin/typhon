"""Changes that the end of an object makes while Python compares the keys of a dictionary."""


class Spark:
    def __del__(self) -> None:
        for n in range(100):
            numbers[Key(1000 + n)] = n


class Box:
    def __init__(self, spark: Spark | None) -> None:
        self.spark = spark


class Key:
    def __init__(self, n: int) -> None:
        self.n = n

    def __hash__(self) -> int:
        return 7

    def __eq__(self, other: object) -> bool:
        box.spark = None
        return isinstance(other, Key) and other.n == self.n


class Quiet:
    """The end of this one changes nothing that anyone compares."""

    def __init__(self, name: str) -> None:
        self.name = name

    def __hash__(self) -> int:
        return 7

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Quiet) and other.name == Quiet(self.name).name

    def __del__(self) -> None:
        ended.append(self.name)


class Copied:
    """Showing one makes another one, which is in no list, but could be."""

    known: dict[int, Copied] = {}

    def __init__(self, n: int) -> None:
        self.n = n

    def copy(self) -> Copied:
        return Copied(self.n + 1)

    def __repr__(self) -> str:
        return f"Copied({self.copy().n})"

    def __del__(self) -> None:
        self.known.pop(self.n, None)


ended: list[str] = []
box = Box(None)
numbers = {Key(n): n for n in range(5)}
box.spark = Spark()
print(numbers.get(Key(3)), len(numbers), {Quiet("a"): 1}[Quiet("a")])
print([Copied(1)])
