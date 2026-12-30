"""Class methods and static methods of generic classes."""


class Bag[T]:
    def __init__(self, item: T, count: int) -> None:
        self.item = item
        self.count = count

    @classmethod
    def of(cls, item: T, count: int) -> "Bag[T]":
        return Bag(item, count)

    @staticmethod
    def pair(a: T, b: T) -> list[T]:
        return [a, b]

    def show(self) -> str:
        return f"{self.item} x{self.count}"


print(Bag.of("a", 2).show())
print(Bag.of(1.5, 1).show())
print(Bag.of(7, 3).show())
print(Bag.pair(1, 2), Bag.pair("a", "b"))
print(Bag("z", 1).of("y", 2).show())


class Registry[K, V]:
    made = 0

    def __init__(self) -> None:
        self.items: dict[K, V] = {}

    @classmethod
    def with_item(cls, key: K, value: V) -> "Registry[K, V]":
        new: Registry[K, V] = Registry()
        new.items[key] = value
        return new

    @staticmethod
    def swapped(key: K, value: V) -> tuple[V, K]:
        return value, key

    @staticmethod
    def name() -> str:
        return "registry"


def use[T](x: T) -> list[T]:
    return Bag.pair(x, x)


print(Registry.with_item("a", 1).items, Registry.with_item(1, "a").items)
print(Registry.swapped("a", 1), Registry.swapped(1, "a"), Registry.swapped(2, "b"), Registry.name())
print(use(1), use("a"), use((1, "a")), use(Bag.of(1.5, 2).count))
many = [Bag.of(i, i).show() for i in range(3)] + [Bag.of(str(i), i).show() for i in range(3)]
print(many)
