"""`id` of objects that are nothing but a few values."""


class Pair:
    def __init__(self, names: dict[str, int], numbers: list[int]) -> None:
        self.names = names
        self.numbers = numbers

    def size(self) -> int:
        return len(self.names) + len(self.numbers)


class Owner:
    def __init__(self) -> None:
        self.names: dict[str, int] = {}

    def pair(self) -> Pair:
        return Pair(self.names, [1])


def shown(pair: Pair) -> str:
    return f"<at {hex(id(pair))}>"


owner = Owner()
print(owner.pair().size(), shown(owner.pair()).startswith("<at 0x"), id(owner) == id(owner))
first, second = owner.pair(), owner.pair()
same = first
print(id(first) == id(same), id(first) == id(second), shown(first) == shown(same))
