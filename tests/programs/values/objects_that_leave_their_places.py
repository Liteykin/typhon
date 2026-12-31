"""An object that is read from a place right before another one is put there takes over the owner that the place had. The
same goes for the attribute of an object that ends right after it was read. Neither may happen if something in between
lets go of the object, or if somebody else still has the other one."""


class Node:
    def __init__(self, name: str, next: "Node | None" = None) -> None:
        self.name = name
        self.next = next


class Pair:
    def __init__(self, left: Node, right: Node) -> None:
        self.left = left
        self.right = right


def names(node: Node | None) -> list[str]:
    found: list[str] = []
    while node is not None and len(found) < 6:
        found.append(node.name)
        node = node.next
    return found


def chain(size: int) -> Node | None:
    first: Node | None = None
    for i in range(size):
        first = Node(f"node {i}", first)
    return first


def turned(node: Node | None) -> Node | None:
    done: Node | None = None
    while node is not None:
        rest = node.next
        node.next = done
        done = node
        node = rest
    return done


def walked(size: int, keep: int) -> tuple[list[str], list[str]]:
    """Each node ends when the next one is read, except for one that a list has, too."""
    node, kept, seen = chain(size), [Node("none")], [""]
    while node is not None:
        seen.append(node.name)
        if len(seen) == keep:
            kept.append(node)
        node = node.next
    fresh = [Node(f"fresh {i}") for i in range(size)]
    return seen, names(kept[-1]) + names(fresh[-1])


def swapped(pair: Pair) -> None:
    pair.left, pair.right = pair.right, pair.left


def swapped_between(one: Pair, other: Pair) -> None:
    """Both can be the same."""
    left, right = one.left, other.right
    one.left = right
    other.right = left


def cleared_in_between(pair: Pair, all: list[Node], other: Node) -> str:
    """The list lets go of its object while the attribute still has it, or not."""
    node = pair.left
    all[0] = other
    pair.left = other
    fresh = Node("fresh " + node.name)
    return node.name + ", " + fresh.name


def replaced_twice(one: Pair, other: Pair, a: Node, b: Node) -> list[str]:
    """If both are the same object, `node` has left its place before the second line."""
    node = one.left
    other.left = a
    one.left = b
    fresh = [Node("fresh"), Node("fresher")]
    return [node.name, one.left.name, other.left.name, fresh[-1].name]


def called_in_between(pair: Pair, other: Node, rounds: int) -> str:
    node = pair.left
    drop_all(pair, rounds)
    fresh = Node("made later")
    pair.left = other
    return node.name + ", " + fresh.name


def drop_all(pair: Pair, rounds: int) -> None:
    if rounds:
        drop_all(pair, rounds - 1)
    pair.left = pair.right = Node("dropped")


def taken_from_a_list(nodes: list[Node], at: int, other: Node) -> Node:
    node = nodes[at]
    nodes[at] = other
    return node


def used_last_before(pair: Pair, other: Node) -> int:
    """Nobody needs the object any more when its place gets another one."""
    node = pair.left
    size = len(node.name)
    pair.left = other
    fresh = Node("x" * size)
    return size + len(fresh.name)


def put_into_itself(node: Node) -> list[str]:
    rest = node.next
    node.next = node
    if rest is not None:
        rest.next = rest
    return names(node)[:2] + names(rest)[:2]


current = Node("first", Node("second"))


def advance(other: Node) -> str:
    """A variable of the module is a place, too."""
    global current
    before = current
    current = other
    return before.name + " -> " + current.name


def left_of(pair: Pair) -> Node:
    return Pair(pair.right, pair.left).right


def first_of_a_new_one(name: str) -> str:
    """The pair ends right after its attribute was read."""
    node = Pair(Node(name + " left"), Node(name + " right")).left
    fresh = Pair(Node("a"), Node("b"))
    return node.name + fresh.left.name + fresh.right.name


def read_from_shared(pair: Pair) -> list[str]:
    """Another variable has the pair, so its attribute has to stay there."""
    all = [pair, Pair(Node("c"), Node("d"))]
    found: list[str] = []
    while all:
        node = all.pop().left
        fresh = Node("fresh")
        found += [node.name, fresh.name]
    return found + [pair.left.name]


def ends_on_one_way(pairs: list[Pair], other: Pair, ends: bool) -> str:
    """The pair ends right after the read on one way only. On the other one its attribute is read again."""
    pair = pairs.pop()
    node = pair.left
    if ends:
        fresh = Node("fresh")
        return node.name + ", " + fresh.name
    other.left = Node("other")
    return node.name + ", " + pair.left.name


print(names(chain(0)), names(turned(chain(0))))
for size in range(1, 5):
    print(names(chain(size)), names(turned(chain(size))), walked(size, 3))

pair = Pair(Node("left"), Node("right"))
swapped(pair)
print(pair.left.name, pair.right.name)
swapped_between(pair, pair)
print(pair.left.name, pair.right.name)
swapped_between(pair, Pair(Node("other left"), Node("other right")))
print(pair.left.name, pair.right.name)

shared = Node("shared")
print(cleared_in_between(Pair(shared, shared), [shared], Node("new")), shared.name)
print(cleared_in_between(Pair(Node("own"), shared), [Node("alone")], Node("new")), shared.name)
print(replaced_twice(pair, pair, Node("a"), Node("b")), replaced_twice(pair, Pair(shared, shared), Node("c"), Node("d")))
print([called_in_between(Pair(Node("called"), Node("last")), Node("after"), rounds) for rounds in range(3)])
nodes = [Node(f"item {i}") for i in range(4)]
print([taken_from_a_list(nodes, at, Node(f"new {at}")).name for at in (0, 3, 3, -2)], [node.name for node in nodes])
print(used_last_before(pair, Node("z")), pair.left.name)
print(put_into_itself(Node("a", Node("b"))), put_into_itself(Node("alone")))
print(advance(Node("third")), advance(current), advance(Node("fourth")))
print(left_of(pair).name, first_of_a_new_one("new"), read_from_shared(pair))
print([ends_on_one_way([Pair(Node(f"pair {i}"), shared)], pair, i == 1) for i in range(3)], pair.left.name)
