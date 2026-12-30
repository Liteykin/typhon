"""What `__init__` does before all attributes are there: divisions, deletions, and a failure in the middle."""

made = 0


class Halves:
    def __init__(self, whole: float) -> None:
        self.half = whole / 2.0
        self.double = whole / 0.5


class Counted:
    def __init__(self, number: int) -> None:
        global made
        made += 1
        self.number = (after := number + 1)
        self.after = after
        self.least = max(number, 2)
        self.most = max([number, 3])


class Taken:
    def __init__(self, numbers: list[int]) -> None:
        self.first = numbers[0]
        del numbers[0]
        self.second = numbers[0]
        self.lower = min(numbers[0], self.first)


class Broken:
    def __init__(self, numbers: list[int]) -> None:
        self.names = ["a"]
        self.fifth = numbers[5]


halves, counted, taken = Halves(3.0), Counted(1), Taken([1, 2, 3])
print(halves.half, halves.double, counted.number, counted.after, counted.least, counted.most, made)
print(taken.first, taken.second, taken.lower)
try:
    print(Broken([1]).names)
except IndexError as error:
    print(error)
