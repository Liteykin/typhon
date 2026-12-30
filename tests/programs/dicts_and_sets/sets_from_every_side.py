"""Methods of sets with other sets, dictionaries, and objects of a class below."""


class Animal:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Animal) and self.name == other.name

    def __hash__(self) -> int:
        return hash(self.name)


class Dog(Animal):
    pass


first, second, ages = {1, 2, 3}, {3, 4}, {4: "a", 9: "b", 1: "c"}
print(sorted(first.union(second)), sorted(first.union(second, ages, [7])), sorted(set().union(first)))
print(sorted(first.symmetric_difference(second)), sorted(first.symmetric_difference(ages)), sorted(first.symmetric_difference([1, 1, 8])))
print(sorted(first.intersection(second, ages)), sorted(first.difference(second, ages)), first.isdisjoint(second), first.issubset(ages))
changed = set(first)
changed.symmetric_difference_update(ages)
print(sorted(changed))
changed.symmetric_difference_update(second)
print(sorted(changed))
changed.symmetric_difference_update([9, 9, 5])
print(sorted(changed))
changed.update(second, ages, range(3))
changed.intersection_update(ages, first)
changed.difference_update(second, {1: 1})
print(sorted(changed), changed == set(), len(changed))
dogs = {Dog("Rex"), Dog("Ada")}
animals: set[Animal] = set(dogs)
animals.add(Animal("Tom"))
animals.add(Animal("Rex"))
print(sorted(animal.name for animal in animals), len(dogs), Animal("Ada") in animals)
frozen: frozenset[Animal] = frozenset(dogs)
print(sorted(animal.name for animal in frozen), sorted(animal.name for animal in animals - frozen))
