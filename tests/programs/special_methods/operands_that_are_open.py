"""A method that takes an `object` gets `None` and empty containers as what they are."""


class Bag:
    def __init__(self, count: int) -> None:
        self.count = count

    def show(self, value: object) -> bool:
        if isinstance(value, (tuple, list, dict)):
            print(value, len(value), end="; ")
            return len(value) == self.count
        return False

    def __eq__(self, value: object) -> bool:
        return self.show(value)

    def __lt__(self, value: object) -> bool:
        return self.show(value)

    def __contains__(self, value: object) -> bool:
        return self.show(value)

    def __add__(self, value: object) -> bool:
        return self.show(value)

    def __radd__(self, value: object) -> bool:
        return self.show(value)

    def __iadd__(self, value: object) -> "Bag":
        self.show(value)
        return self

    def __getitem__(self, value: object) -> bool:
        return self.show(value)

    def __setitem__(self, key: object, value: object) -> None:
        self.show(key)
        self.show(value)

    def __call__(self, value: object) -> bool:
        return self.show(value)


bag = Bag(2)
print(bag == (1, None), (None, "a", 1) == bag, bag != (None, None))
print(bag == [], [None, None] == bag, {} == bag, {"a": None, "b": None} == bag, bag == ())
print((1, None) in bag, [] in bag, ([], None) not in bag)
print(bag + (1, None), (1, None) + bag, bag + [None])
print(bag < (1, None), (1, None) > bag)
print(bag[(1, None)], bag[1, None], bag((1.5, None)))
bag[(1, None)] = ("a", None)
bag += (1.5, None, None)
print(bag.count)
