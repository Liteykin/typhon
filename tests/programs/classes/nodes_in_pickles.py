"""Objects that contain others of their class, written with `pickle` and read again."""

import pickle


class Node:
    def __init__(self, value: int, below: "list[Node]") -> None:
        self.value = value
        self.below = below
        self.first: Node | None = below[0] if below else None


a = Node(1, [Node(2, []), Node(3, [])])
b = pickle.loads(pickle.dumps(a))
assert isinstance(b, Node)
print(b.value, [x.value for x in b.below], b.first is b.below[0])
