"""A class that is the only base of some classes, and one of several bases of others."""

import sys


class Node:
    def __init__(self) -> None:
        self.parent: Node | None = None
        self.names: list[str] = []
        for number, _ in enumerate(sys.argv):
            self.names.append(f"name {number}")
        print("a node", len(self.names) > 0)

    def tell(self) -> None:
        for name in self.names[:1]:
            print(name, self.parent is None, self.kind())

    def kind(self) -> str:
        return "node"

    def below[N: Node](self, node: N) -> N:
        node.parent = self
        return node


class Loads:
    def load(self) -> str:
        return "loaded"


class Element(Node):
    def __init__(self, tag: str) -> None:
        super().__init__()
        self.tag = tag

    def kind(self) -> str:
        return f"element {self.tag}, not a {super().kind()}"


class Section(Element):
    pass


class Document(Node, Loads):
    def kind(self) -> str:
        return "document"


for node in Element("a"), Section("b"), Document():
    node.tell()
    print(isinstance(node, Loads), isinstance(node, Element))
print(Document().load())
nodes = [Element("c"), Document(), Section("d")]
for above, node in zip(nodes, nodes[1:]):
    above.below(node).tell()
print(nodes[0].below(Element("e")).tag, [node.parent is None for node in nodes])
