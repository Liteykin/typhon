"""`isinstance` with a generic class in functions that nobody calls with one."""


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item


class Plain:
    def __init__(self) -> None:
        self.item = 1


def tell(x: object) -> str:
    if isinstance(x, Plain):
        return f"{x.item}"
    return "no box"


def tell_box(x: object) -> str:
    if isinstance(x, Box):
        return f"{x.item}"
    return "no box"


print(Box(1).item)
print(tell(Plain()), tell_box(1), tell_box(Plain()))
