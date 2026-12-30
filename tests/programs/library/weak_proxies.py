"""weakref.proxy: attributes and methods of an object that somebody else keeps."""

import weakref


class Tree:
    def __init__(self, name: str) -> None:
        self.name = name
        self.branches: list[Branch] = []
        self.sizes = {"height": 3}

    def __repr__(self) -> str:
        return f"Tree({self.name})"

    def add(self, name: str, length: int = 1) -> "Branch":
        branch = Branch(self, name, length)
        self.branches.append(branch)
        return branch

    @property
    def total(self) -> int:
        return sum(branch.length for branch in self.branches)


class Branch:
    def __init__(self, tree: Tree, name: str, length: int) -> None:
        self.tree = weakref.proxy(tree)
        self.name = name
        self.length = length

    def path(self) -> str:
        return f"{self.tree.name}/{self.name}"

    def share(self) -> float:
        return self.length / self.tree.total


oak = Tree("oak")
left, right = oak.add("left"), oak.add("right", length=3)
print(left.path(), right.path(), left.share(), right.share())
print(left.tree, str(left.tree), f"{right.tree}", bool(left.tree))

proxy = weakref.proxy(oak)
print(proxy.name, proxy.total, proxy.branches[0].name, proxy.sizes["height"], len(proxy.branches))
proxy.name = "elm"
proxy.name += "s"
proxy.sizes["width"] = 2
proxy.branches.append(Branch(oak, "top", 6))
print(oak, oak.sizes, oak.total, left.path())
print(proxy == left.tree, proxy == weakref.proxy(oak), proxy is proxy)
new = proxy.add("new", 10)
print(new.path(), new.share(), [branch.name for branch in proxy.branches])


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x == other.x


one, same, two = Point(1), Point(1), Point(2)
print(weakref.proxy(one) == weakref.proxy(same), weakref.proxy(one) == weakref.proxy(two), weakref.proxy(one) == same)

ending = weakref.proxy(two, lambda gone: print("two is gone"))
del two


def use(what: str) -> None:
    try:
        match what:
            case "attribute":
                print(proxy.name)
            case "method":
                print(proxy.add("late").name)
            case "assignment":
                proxy.name = "x"
            case "text":
                print(str(proxy))
            case "truth":
                print(bool(proxy))
            case "comparison":
                print(proxy == proxy)
            case _:
                print(left.path())
    except ReferenceError as error:
        print(what, "ReferenceError:", error)


use("attribute")
branches = oak.branches
del oak
for what in ["attribute", "method", "assignment", "text", "truth", "comparison", "branch"]:
    use(what)
print(len(branches))
