"""Pickles of objects that contain objects of the same class and of one above it."""

from dataclasses import dataclass
import pickle


@dataclass
class Node:
    value: int
    next: "Node | None" = None


@dataclass
class Named(Node):
    name: str = "a"


nodes: list[Node] = [Node(1, Named(2)), Named(3, Node(4))]
print(pickle.loads(pickle.dumps(nodes)) == nodes)
print(pickle.loads(pickle.dumps((Node(1), Named(2, name="b")))))
