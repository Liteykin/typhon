"""Two classes whose `__eq__` compares what they hold, and what is a tuple in one of them."""


class Near:
    def __init__(self, wanted: object) -> None:
        self.wanted = wanted

    def __eq__(self, other: object) -> bool:
        if isinstance(other, tuple) and isinstance(self.wanted, tuple):
            return len(other) == len(self.wanted) and all([a == b for a, b in zip(other, self.wanted)])
        return isinstance(other, Whole) and other.value == self.wanted


class Whole:
    def __init__(self, value: object) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, (Whole, Near)):
            return isinstance(other, tuple) and self.value == other
        return self.value == (other.value if isinstance(other, Whole) else other.wanted)


def pick(number: int) -> int | tuple[float, int] | tuple[str, ...]:
    if number == 0:
        return 1
    return (0.5, 1) if number == 1 else ("a", "b")


for number in range(3):
    value = pick(number)
    print(Near(value) == Whole(value), Whole(value) == Near(value), Whole(value) == value, value == Near((0.5, 1)))
