"""A long list of objects that are written out."""


class Row:
    def __init__(self, name: str) -> None:
        self.name = name
        self.parts: list[int] = []


rows = [
    # Repeated:
    Row("row 0"),
    Row("another row 0"),
    Row("a third row 0"),
    Row("the last row 0"),
    # Once:
]
print(len(rows))
