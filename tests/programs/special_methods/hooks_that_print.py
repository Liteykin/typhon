"""Methods that do more than answer."""


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name
        self.asked = 0

    def __repr__(self) -> str:
        print("repr of", self.name)
        self.asked += 1
        return f"Loud({self.name}, {self.asked})"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Loud):
            return False
        print("eq", self.name, other.name)
        return self.name == other.name

    def __hash__(self) -> int:
        print("hash", self.name)
        return len(self.name)


class Tree:
    def __init__(self, value: int, children: "list[Tree]") -> None:
        self.value = value
        self.children = children

    def __repr__(self) -> str:
        if not self.children:
            return str(self.value)
        return f"{self.value}{self.children}"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Tree) and self.value == other.value and self.children == other.children


a, b, c = Loud("a"), Loud("bb"), Loud("c")
print([a, b])
print("before", [a], "after")
print(f"{[a, b]}|{[c]}")
print(a.asked, b.asked)
print([a, b] == [a, b])
print([a, b] == [Loud("a"), Loud("bb")])
print(Loud("c") in [a, b, c], b in [a, b, c])
_ = [a] == [c]
seen = {a: 1, b: 2}
print(seen[Loud("bb")], Loud("d") in seen)
seen[c] = 3
print(len(seen))
s = {a, b}
s.add(Loud("a"))
s.discard(Loud("bb"))
print(len(s))
tree = Tree(1, [Tree(2, []), Tree(3, [Tree(4, []), Tree(5, [])])])
print(tree, [tree], tree == Tree(1, [Tree(2, []), Tree(3, [Tree(4, []), Tree(5, [])])]))
print(tree == Tree(1, [Tree(2, []), Tree(3, [Tree(4, []), Tree(6, [])])]))


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name

    def __repr__(self) -> str:
        return f"Shape {self.name}"


class Circle(Shape):
    def __init__(self, r: float) -> None:
        super().__init__("circle")
        self.r = r

    def __repr__(self) -> str:
        return super().__repr__() + f" of {self.r}"


class Square(Shape):
    def __str__(self) -> str:
        return "a square"


shapes: list[Shape] = [Shape("?"), Circle(1.5), Square("sq")]
print(shapes, [str(s) for s in shapes])
print({"all": shapes})
