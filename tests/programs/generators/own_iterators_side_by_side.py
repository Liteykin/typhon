"""`zip` takes objects of one's own classes too."""


class Down:
    def __init__(self, number: int) -> None:
        self.number = number

    def __iter__(self) -> "Down":
        return self

    def __next__(self) -> int:
        if self.number == 0:
            raise StopIteration
        self.number -= 1
        return self.number


for first, second in zip(Down(3), Down(2)):
    print(first, second)
print(list(zip(Down(2), [1, 2, 3], "abc")), dict(zip(Down(3), Down(3))))
for place, (first, second) in enumerate(zip(Down(3), range(5))):
    print(place, first, second)
