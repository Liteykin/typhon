"""The pattern of a sequence for values that can also be an object below a list or a tuple."""


class Stack(list[int]):
    pass


class Row(tuple[int, ...]):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, tuple) and super().__eq__(other)

    def __hash__(self) -> int:
        return super().__hash__()


def show(x: int | Stack) -> str:
    match x:
        case [first, *rest]:
            return f"{first} {rest}"
        case _:
            return "other"


print(show(Stack([1, 2])), Row([1]) == (1,))
