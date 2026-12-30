"""A class whose objects also come out of class methods and other methods."""


class Bag:
    def __init__(self, items):
        self.items = items

    @classmethod
    def of(cls, item, count):
        return Bag([item] * count)

    @staticmethod
    def pair(a, b):
        return Bag([a, b])

    @property
    def first(self):
        return self.items[0]

    def add(self, item):
        self.items.append(item)
        return self

    def filter(self, keep):
        return Bag([x for x in self.items if keep(x)])

    def zip_with(self, other, f):
        return Bag([f(a, b) for a, b in zip(self.items, other.items)])

    def __eq__(self, other):
        return isinstance(other, Bag) and len(self.items) == len(other.items)

    def __add__(self, other):
        return Bag(self.items + other.items)

    def __str__(self):
        return "Bag(" + ", ".join(str(x) for x in self.items) + ")"


print(Bag([1, 2]).add(3).filter(lambda n: n != 2).first)
print(Bag(["x"]).zip_with(Bag([1.5]), lambda a, b: a * int(b)))
print(Bag([1, 2]) + Bag([3]))
print(Bag([1, 2]) == Bag([3, 4]), Bag([1]) == Bag([3, 4]))
print(Bag.of("a", 2), Bag.pair("a", "b"))
