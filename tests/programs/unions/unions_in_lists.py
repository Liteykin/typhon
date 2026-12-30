"""Lists with items of several types: `sort`, `in`, `index`, `count` and `zip`."""


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Shape) and other.name == self.name

    def __hash__(self) -> int:
        return hash(self.name)

    def __repr__(self) -> str:
        return f"<{self.name}>"

    def __len__(self) -> int:
        return len(self.name)


class Round(Shape):
    pass


def pick(x: int | str) -> int | str:
    return x


numbers: list[int | float] = [3, 1.5, 2, 0.5, -1]
numbers.sort()
print(numbers, sorted(numbers, reverse=True), max(numbers), min(numbers))

mixed: list[int | Shape | str] = [1, Shape("a"), "b", Round("a"), 1]
print(mixed, Shape("a") in mixed, 2 in mixed, "b" in mixed, mixed.index("b"), mixed.count(1))
print(mixed == [1, Shape("a"), "b", Shape("a"), 1], mixed == [1, Shape("a"), "b", Shape("b"), 1])
keys: dict[int | Shape | str, int] = {}
for m in mixed:
    keys[m] = keys.get(m, 0) + 1
print(keys)
for m in mixed:
    if isinstance(m, Round):
        print("round", m.name, len(m))
    elif isinstance(m, Shape):
        print("shape", m.name, len(m))
    elif not isinstance(m, int):
        print("text", m, len(m))


def length(x: str | list[int] | Shape) -> int:
    return len(x)


print(length("abc"), length([1, 2]))
names = {"a": 1}
key: str | int = "a"
print(pick(key) in names, pick(key) in {1: 2}, pick(key) in range(5), pick(key) in (1, "a"))
key = 3
print(pick(key) in names, pick(key) in {1: 2}, pick(key) in range(5), pick(key) in (1, "a"))
nested: list[list[int | str]] = [[1], ["a", 2]]
nested.append(["x", 3])
print(nested)
maybe: list[int | str | None] = [None, 1, "x"]
print(maybe, None in maybe, maybe.count(None))
print([x for x in maybe if x is not None])
print([x for x in maybe if isinstance(x, int)])
print({str(x): x for x in maybe})
print([(x, y) for x, y in zip(maybe, mixed)])
for i, x in enumerate(maybe):
    print(i, x)
big: int | str = 10 ** 30
print(big)
nan = float("nan")
one: list[int | float | bool] = [1, 1.0, True, 2.0]
same: list[int | float | bool] = [1.0, True, 1, 2]
print(one == same, one.index(2), one.count(1), one.count(1.0))
pair: tuple[int | str, float] = (1, 2.0)
other: tuple[int | str, float] = ("a", 2.0)
print(pair == other, pair == (1, 2.0), pair != other)
things: list[Shape | int | None] = [Shape(""), Shape("x"), 0, 1, None]
print([bool(t) for t in things], ["y" if t else "n" for t in things])
print(things, str(things[0]), f"{things[1]} {things[2]!r}")
print(hash(things[1]) == hash("x"), things[1] == things[1], things[1] == things[2], things[1] == Shape("x"))


def count_mixed(xs: list[int | str]) -> int:
    return sum(1 for x in xs)


def count_numbers(xs: list[int | float]) -> int:
    n = 0
    for x in xs:
        n += 1
    return n


print(count_mixed([1, "a"]), count_numbers([1, 2.5]))
