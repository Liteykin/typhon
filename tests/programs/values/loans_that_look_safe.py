"""Objects that lose their place in a way that is easy to overlook, while somebody still reads them."""

import sys

ONE = len(sys.argv)


def made(name: str) -> str:
    """A text that isn't a part of the program."""
    return name * ONE + str(ONE)


class Node:
    def __init__(self, name: str, below: "Node | None" = None) -> None:
        self.name = made(name)
        self.below = below
        self.children: list[Node] = []


class Twice:
    """Its `__init__` sets attributes that have a value already."""

    def __init__(self, node: Node, name: str) -> None:
        self.node = node
        self.label = node.name
        self.rename(name)
        self.node = Node(name)
        for part in "xy":
            self.label = made(part)

    def rename(self, name: str) -> None:
        self.label = made(name)


class Above(Twice):
    def __init__(self, node: Node, name: str) -> None:
        super().__init__(node, name)
        self.node = Node(name + name)


class Again:
    def __init__(self, node: Node) -> None:
        self.node = node


class Repeats(Again):
    """The `__init__` of its base sets the same attribute more than once."""

    def __init__(self, node: Node) -> None:
        super().__init__(node)
        self.names: list[str] = []
        for part in "fg":
            before = self.node
            super().__init__(Node(part))
            after = Node("w")
            self.names += [before.name, self.node.name, after.name]


class Holder:
    def __init__(self) -> None:
        self.top = Node("a", Node("b", Node("c")))
        self.words = {made("k"): Node("v")}

    def shorten(self) -> int:
        """Nobody owns the first node after this, apart from whoever took it before."""
        below = self.top.below
        if below is not None:
            self.top = below
        return ONE

    def forget(self) -> int:
        self.words = {}
        return ONE


def set_again() -> str:
    """Both ways of making an object let go of nodes and texts."""
    given = Node("d")
    names = [given.name]
    first = Twice(given, given.name)
    node, label = first.node, first.label
    first.rename("e")
    second = Above(node, node.name)
    first.node = second.node
    names += [node.name, label, first.label, second.label, first.node.name]
    return " ".join(names + Repeats(Node("h")).names)


def through_two_places(holder: Holder) -> str:
    """The name is safe only as long as the node is, and the node only as long as its place."""
    name = holder.top.name
    below = holder.top.below
    done = holder.shorten() + holder.shorten()
    return name + (below.name if below is not None else "") + str(done) + holder.top.name


def through_a_dictionary(holder: Holder) -> str:
    found = holder.words.get(made("k"))
    keys = [key for key in holder.words]
    done = holder.forget()
    return (found.name if found is not None else "") + keys[0] + str(done)


def owner_goes_first() -> list[str]:
    """The children are read when the node that has them is gone."""
    root = Node("r")
    root.children = [Node("s"), Node("t")]
    root.children[0].children = [Node("u")]
    waiting, names = [root], list[str]()
    del root
    while waiting:
        node = waiting.pop()
        names.append(node.name)
        children = node.children
        node = Node("z")
        waiting.extend(children)
    return names


def copied(node: Node) -> Node:
    """Lets go of nothing that was there before."""
    copy = Node(node.name)
    copy.children = [copied(child) for child in node.children]
    return copy


def far_away(node: Node) -> str:
    """There are more places on the way to the last node than anybody wants to look at."""
    last = node.children[0].children[0].children[0].children[0].children[0].children[0]
    last = last.children[0].children[0].children[0].children[0].children[0].children[0]
    last = last.children[0].children[0].children[0].children[0].children[0].children[0]
    last = last.children[0].children[0].children[0].children[0].children[0].children[0]
    last = last.children[0].children[0].children[0].children[0].children[0].children[0]
    last = last.children[0].children[0].children[0].children[0].children[0].children[0]
    copy = copied(node)
    node.children = []
    return last.name + copy.name


def chain(length: int) -> Node:
    node = Node("end")
    for number in range(length):
        above = Node(str(number))
        above.children.append(node)
        node = above
    return node


def one_place_two_names(nodes: list[Node]) -> str:
    """Both lists are the same one, so what is taken from one of them is gone from the other."""
    same = nodes
    first = nodes[0]
    same[0] = Node("m")
    last = nodes[-1]
    same.pop()
    nodes[0], nodes[1] = nodes[1], nodes[0]
    return first.name + last.name + nodes[0].name + nodes[1].name


def added_to_a_set(words: set[str], word: str) -> str:
    """Adding keeps the old one, if there is one that is equal."""
    old = [one for one in words]
    words.add(made(word))
    words |= {made("n")}
    kept = [one for one in words if one == old[0]][0]
    words.discard(made(word))
    return kept + old[0] + str(len(words))


for _ in range(3):
    print(set_again())
    print(through_two_places(Holder()), through_a_dictionary(Holder()))
    print(far_away(chain(36)), far_away(chain(40)))
    print(owner_goes_first(), one_place_two_names([Node("i"), Node("j"), Node("k")]))
    print(added_to_a_set({made("o")}, "o"), added_to_a_set({made("p")}, "q"))
