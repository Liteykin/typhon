"""Many classes with attributes and methods, and objects of them."""

total = 0


# Repeated:
class Row_0:
    count = 0

    def __init__(self, name: str, size: int) -> None:
        self.name = name
        self.size = size
        self.parts: list[int] = []

    def add(self, part: int) -> None:
        self.parts.append(part)
        self.size += part

    @classmethod
    def made(cls) -> None:
        cls.count += 1


row_0 = Row_0("row", 0)
row_0.add(2)
Row_0.made()
total += row_0.size + Row_0.count
# Once:
print(total)
