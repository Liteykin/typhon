"""Objects that end while others are shown or put in order can let go of what they have themselves."""

from __future__ import annotations


class Tree:
    count = 0

    def __init__(self, n: int, kids: list[Tree]) -> None:
        self.n = n
        self.kids = kids
        self.last: Tree | None = kids[-1] if kids else None
        Tree.count += 1

    def __lt__(self, other: Tree) -> bool:
        return self.copy().n < other.n

    def __repr__(self) -> str:
        return f"{self.copy().n}{sorted(self.kids)}"

    def copy(self) -> Tree:
        return Tree(self.n, self.kids)

    def __del__(self) -> None:
        Tree.count -= 1
        self.kids = []
        self.last = None


class Peer:
    """The best one is there already, so that showing it ends nothing."""

    def __init__(self, n: int) -> None:
        self.n = n
        self.others: list[Peer] = []

    def best(self) -> Peer:
        return self.others[-1] if self.others else self

    def __repr__(self) -> str:
        return f"<{self.n}, {self.best().n}>"

    def __del__(self) -> None:
        peers.clear()


tree = Tree(3, [Tree(2, []), Tree(1, [Tree(9, [])])])
print(tree, sorted([tree, tree]), Tree.count)
print(tree.kids, tree.last, max(tree.kids, key=lambda kid: kid.n), Tree.count)
del tree
print(Tree.count)

peers: list[Peer] = []
first, second = Peer(1), Peer(2)
first.others.append(second)
peers.extend([first, second])
print(first, peers)
del first
print(peers)
peers.append(second)
print(peers, second.best())
