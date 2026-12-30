"""A generic class and a generic function for many types."""

total = 0


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def get(self) -> T:
        return self.item


def first[T](items: list[T]) -> T:
    return items[0]


# Repeated:
class Thing_0:
    size = 0


total += Box(Thing_0()).get().size + first([Thing_0()]).size
# Once:
print(total)
