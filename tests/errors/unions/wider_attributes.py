"""A value that doesn't fit into what a place is declared as, with the place that decides it."""


class Box:
    size = 1

    def __init__(self) -> None:
        self.items = [1]
        self.name: str = "a"
        self.other: Box | None = None


def f(box: Box, table: dict[str, int], rows: list[list[int]]) -> None:
    box.items = ["a"]
    box.items[0] = "a"
    box.items.append("a")
    box.name = 5
    box.other = 5
    box.size = "a"
    Box.size = "a"
    table["a"] = "b"
    rows[0][0] = "a"
    rows[0] = [None]
    rows.append(["a"])
    (box.name, table["b"]) = (1, "a")
