"""`isinstance` for a type that is `None` or one other type, which has it inside again."""


class Node[Item]:
    def __init__(self, item: Item) -> None:
        self.item = item


type Chain = tuple[int, Chain] | None
type Nodes = Node[Nodes] | None


def chain(length: int) -> Chain:
    return (length, chain(length - 1)) if length > 0 else None


def nodes(count: int) -> Nodes:
    return Node(nodes(count - 1)) if count > 0 else None


def length_of(value: Chain) -> int:
    return 1 + length_of(value[1]) if isinstance(value, tuple) else 0


def count_of(value: Nodes) -> int:
    return 1 + count_of(value.item) if isinstance(value, Node) else 0


for size in range(3):
    a, b = chain(size), nodes(size)
    print(isinstance(a, tuple), isinstance(b, Node), length_of(a), count_of(b), a)
