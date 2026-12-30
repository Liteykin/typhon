"""Loops over lists that nobody else has, whose objects have a `__del__`."""


class Box:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  -", self.name)


class Shelf:
    def __init__(self, count: int) -> None:
        self.boxes = [Box(f"b{i}") for i in range(count)]

    def __getitem__(self, at: int) -> list[Box]:
        return [self.boxes[at]]


def make(n: int) -> list[Box]:
    return [Box(f"m{i}") for i in range(n)]


for box in Shelf(4).boxes[1:]:
    print(box.name, end=" ")
print()
for box in make(3):
    print("in", box.name)
for box in make(4)[1:]:
    print("slice", box.name)
for box in make(4)[::-1]:
    print("back", box.name)
for box in Shelf(2)[1]:
    print("item", box.name)
names = [box.name for box in make(1)]
print(names)
for i, box in enumerate(make(2)):
    print(i, box.name)
for box, other in zip(make(2), make(2)):
    print(box.name, other.name)
print("end")
