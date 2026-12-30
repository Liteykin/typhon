"""`__eq__`, `__hash__`, `__lt__` and `__repr__` of classes below each other."""


class Animal:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Animal):
            return NotImplemented
        return self.name == other.name

    def __hash__(self) -> int:
        return len(self.name)

    def __repr__(self) -> str:
        return f"{type_of(self)}:{self.name}"

    def __lt__(self, other: "Animal") -> bool:
        return self.name < other.name


class Dog(Animal):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Dog) and super().__eq__(other)

    def __hash__(self) -> int:
        return 7


class Puppy(Dog):
    def __lt__(self, other: Animal) -> bool:
        return True


def type_of(a: Animal) -> str:
    if isinstance(a, Puppy):
        return "Puppy"
    return "Dog" if isinstance(a, Dog) else "Animal"


zoo: list[Animal] = [Animal("cat"), Dog("rex"), Puppy("bo"), Animal("rex")]
print(zoo, zoo.index(Animal("rex")), zoo.index(Dog("rex")), Animal("bo") in zoo)
print(sorted(zoo), max(zoo), min(zoo))
print({a: a.name for a in zoo})
print(len(set(zoo)), Dog("rex") in {Animal("rex")}, Animal("rex") == Dog("rex"), [Animal("rex")] == [Dog("rex")])
pairs = [(1, a) for a in zoo]
pairs.sort()
print(pairs, pairs[0] == (1, Puppy("bo")), pairs.count((1, Dog("rex"))))
d: dict[str, Animal | None] = {"a": Dog("x"), "b": None}
print(d == {"a": Dog("x"), "b": None}, d == {"a": Animal("x"), "b": None}, d == {"b": None, "a": None})


class Node:
    def __init__(self, value: int, next: "Node | None") -> None:
        self.value = value
        self.next = next

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Node) and self.value == other.value and self.next == other.next

    def __repr__(self) -> str:
        return f"{self.value}->{self.next!r}"


chain = Node(1, Node(2, Node(3, None)))
print([chain], [chain] == [Node(1, Node(2, Node(3, None)))], (chain, 1) == (Node(1, None), 1))


class Weird:
    def __init__(self, n: float) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Weird) and self.n < other.n


w = Weird(1.5)
print([Weird(1.0)] == [Weird(2.0)], [Weird(2.0)] == [Weird(1.0)], w == w, Weird(0.5) in [w])
