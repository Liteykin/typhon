"""Lists of several types that get items of fewer, and a class based on `list` with its own `+=`."""


class Row(list[int]):
    def __iadd__(self, other: list[int]) -> "Row":
        print("adding", other)
        self.extend(other)
        return self


row = Row([1])
row += [2]
row[0:1] = [5, 6]
row *= 2
print(row, row[1:], row + [1], len(row))
mixed: list[int | str] = [1]
mixed += ["a"]
mixed.extend([1, 2])
maybe: list[int | None] = [None]
maybe += [1, 2]
print(mixed, maybe)
