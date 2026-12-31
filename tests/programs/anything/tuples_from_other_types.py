"""A tuple that comes out of a type such as `int | tuple[float, int]` stays what it is in an `object`."""


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("end of", self.name)


class Holder:
    def __init__(self, value: object) -> None:
        self.value = value
        self.others: list[object] = [value]
        self.named: dict[str, object] = {"value": value}

    def size(self) -> int:
        value = self.value
        return len(value) if isinstance(value, tuple) else 0


def show(value: object) -> str:
    if not isinstance(value, tuple):
        return f"no tuple {value}"
    return f"{len(value)} {value[0]} {value[-1]} {[part for part in value]} {value}"


def ask(value: int | tuple[float, int]) -> str:
    return show(value)


def perhaps(value: tuple[str, str, str] | None) -> str:
    return show(value)


def fill(value: int | tuple[float, int] | tuple[str, ...]) -> Holder:
    holder = Holder(value)
    holder.others.append(value)
    holder.others.insert(0, value)
    return holder


def total(value: object) -> float:
    if isinstance(value, tuple):
        return sum([total(part) for part in value])
    return float(value) if isinstance(value, (int, float)) else 0.0


def nested(value: int | str | tuple[int, tuple[float, int]]) -> float:
    return total(value)


def is_same(left: object, right: object) -> bool:
    return isinstance(left, tuple) and isinstance(right, tuple) and left == right


def compare(left: int | tuple[float, int], right: int | tuple[int, ...]) -> bool:
    return is_same(left, right)


def starts_with[T](value: T, other: object) -> tuple[T, bool]:
    return value, isinstance(other, tuple) and len(other) == 2 and other[0] == value


def starts(value: int | tuple[float, int]) -> bool:
    return starts_with(0.5, value)[1]


def follow(value: object) -> None:
    while isinstance(value, tuple) and len(value) > 1:
        print(value[0], end=" ")
        value = value[1]
    print(value)


def keep(value: object, kept: list[object]) -> object:
    if isinstance(value, tuple):
        kept += [value, value[0]]
        return value
    return kept


def give(value: int | tuple[list[int], str]) -> object:
    kept: list[object] = []
    found = keep(value, kept)
    print(kept)
    return found


def look(value: object) -> int:
    return len([part for part in value]) if isinstance(value, tuple) else 0


def end(value: int | tuple[Loud, int]) -> int:
    count = look(value)
    print("looked")
    return count


print(ask((0.5, 1)), "/", ask(3))
print(perhaps(("a", "b", "c")), "/", perhaps(None))
for holder in [fill(1), fill((0.5, 1)), fill(("a", "b", "c"))]:
    print(holder.size(), [show(other) for other in holder.others], show(holder.named["value"]))
print(nested(1), nested("a"), nested((1, (0.5, 2))))
print(compare((1.0, 2), (1, 2)), compare((1.0, 2), (1, 2, 3)), compare(1, 1))
print(starts((0.5, 1)), starts((1.5, 1)), starts(1), starts_with("a", ("a", "b")), starts_with(1, (1,)))
follow((1, (2, (3, 4))))
pairs: list[int | tuple[float, int]] = [1, (0.5, 2)]
for pair in pairs:
    follow(pair)
print(give(1), give(([1, 2], "a" * 3)))
print(end((Loud("one"), 1)), end(1))
