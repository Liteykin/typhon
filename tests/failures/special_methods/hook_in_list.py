"""The `__repr__` of an item divides by zero while its list is printed."""


class Bad:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"{10 // self.n}"


def show(items: list[Bad]) -> None:
    print("start")
    print("items", items, len(items))


show([Bad(1), Bad(5)])
show([Bad(1), Bad(0)])
