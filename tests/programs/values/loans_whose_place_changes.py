"""An object that was read from somewhere lasts as long as that place has it. Here the place gets another object, or goes
away itself, while the first one is still in use. Every way has classes of its own, because what is safe for one says
nothing about the others. Functions with a `try` stay functions, so their callers only know what they can do."""

import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass, field

ONE = len(sys.argv)


def made(name: str) -> str:
    """A text that isn't a part of the program."""
    return name * ONE + str(ONE)


@dataclass
class Popped:
    name: str
    uses: int = 0


def pop(items: list[Popped]) -> None:
    """The list loses it first, and the last owner lets go of it only later."""
    try:
        first = items[0]
        first.uses += 1
        last = items.pop()
        last.uses += 1
        print(last.name, last.uses)
        new = Popped(made("new"))
        new.uses += 5
        print(first.name, first.uses, new.name, new.uses, len(items))
    except IndexError:
        print("nothing there")


@dataclass
class Inner:
    name: str
    uses: int = 0


@dataclass
class Outer:
    inner: Inner
    uses: int = 0


def pop_before(items: list[Outer]) -> None:
    """When the inner one is read, the outer one has lost its place already."""
    try:
        first = items[0]
        first.uses += 1
        last = items.pop()
        inner = first.inner
        inner.uses += 1
        print(last.uses)
        new = Inner(made("new"))
        new.uses += 5
        print(inner.name, inner.uses, new.name, new.uses, len(items))
    except IndexError:
        print("nothing there")


@dataclass
class Leaf:
    name: str
    uses: int = 0


@dataclass
class Branch:
    leaf: Leaf
    uses: int = 0


@dataclass
class Tree:
    root: Branch | None


def cut(tree: Tree) -> int:
    try:
        tree.root = None
        return 1
    except ValueError:
        return 0


def chain(tree: Tree) -> None:
    """Not the place itself changes, but the one that it was reached through."""
    root = tree.root
    if root is None:
        return
    leaf = root.leaf
    leaf.uses += 1
    print(cut(tree))
    new = Leaf(made("new"))
    new.uses += 5
    print(leaf.name, leaf.uses, new.name, new.uses, tree.root is None)


@dataclass
class Part:
    name: str
    uses: int = 0


@dataclass
class Whole:
    part: Part
    uses: int = 0


def build(name: str) -> Whole:
    try:
        return Whole(Part(made(name)))
    except ValueError:
        return Whole(Part("no"))


def root() -> None:
    """What this function has itself goes away after its last use."""
    whole = build("whole")
    whole.uses += 1
    part = whole.part
    print(whole.uses)
    new = Part(made("new"))
    new.uses += 5
    print(part.name, part.uses, new.name, new.uses)


@dataclass
class Turn:
    name: str
    uses: int = 0


@dataclass
class Wheel:
    turn: Turn
    uses: int = 0


def turning(name: str) -> Wheel:
    try:
        return Wheel(Turn(made(name)))
    except ValueError:
        return Wheel(Turn("no"))


def handed_on() -> None:
    """The loop takes its owner over, and lets go of it in the first round."""
    wheel = turning("wheel")
    turn = wheel.turn
    turn.uses += 1
    for count in range(ONE + 1):
        wheel.uses += count
        print(wheel.uses, wheel.turn.uses)
        wheel = turning("next")
        wheel.turn.uses += 5
    print(turn.name, turn.uses, wheel.turn.name)


@dataclass
class Shown:
    name: str
    uses: int = 0


shown = Shown(made("shown"))


def show_next() -> int:
    global shown
    try:
        shown = Shown(made("next"))
        return 1
    except ValueError:
        return 0


def variable() -> None:
    before = shown
    before.uses += 1
    print(show_next())
    new = Shown(made("new"))
    new.uses += 5
    print(before.name, before.uses, new.name, new.uses, shown.name)


@dataclass
class Held:
    name: str
    uses: int = 0


def shared() -> None:
    current = Held(made("held"))

    def change() -> int:
        nonlocal current
        try:
            current = Held(made("next"))
            return 1
        except ValueError:
            return 0

    before = current
    before.uses += 1
    print(change())
    new = Held(made("new"))
    new.uses += 5
    print(before.name, before.uses, new.name, new.uses, current.name)


@dataclass
class Of:
    name: str
    uses: int = 0


class Registry:
    latest: Of = Of(made("of"))


def register() -> int:
    try:
        Registry.latest = Of(made("next"))
        return 1
    except ValueError:
        return 0


def of_class() -> None:
    before = Registry.latest
    before.uses += 1
    print(register())
    new = Of(made("new"))
    new.uses += 5
    print(before.name, before.uses, new.name, new.uses, Registry.latest.name)


@dataclass
class Edge:
    name: str
    uses: int = 0


@dataclass
class Circle:
    size: int
    edge: Edge


@dataclass
class Square:
    edge: Edge
    size: int


def redraw(circle: Circle, square: Square) -> int:
    try:
        circle.edge = Edge(made("round"))
        square.edge = Edge(made("straight"))
        return 1
    except ValueError:
        return 0


def union(shape: Circle | Square, circle: Circle, square: Square) -> None:
    """Where it is depends on the object."""
    edge = shape.edge
    edge.uses += 1
    print(redraw(circle, square))
    new = Edge(made("new"))
    new.uses += 5
    print(edge.name, edge.uses, new.name, new.uses, shape.edge.name)


@dataclass
class Value:
    name: str
    uses: int = 0


class Box:
    def __init__(self) -> None:
        self._value = Value(made("value"))

    @property
    def value(self) -> Value:
        return self._value

    @value.setter
    def value(self, value: Value) -> None:
        try:
            self._value = value
        except ValueError:
            print("no")


class SmallBox(Box):
    def __init__(self) -> None:
        super().__init__()
        self.size = ONE


def setter(box: Box) -> None:
    before = box.value
    before.uses += 1
    box.value = Value(made("next"))
    new = Value(made("new"))
    new.uses += 5
    print(before.name, before.uses, new.name, new.uses, box.value.name)


@dataclass
class Link:
    name: str
    next: "Link | None" = None
    uses: int = 0


@dataclass
class Chain:
    first: Link | None = None


def unlink(chain: Chain) -> int:
    try:
        first = chain.first
        if first is not None:
            chain.first = first.next
        return 1
    except ValueError:
        return 0


def loop(chain: Chain) -> None:
    """The one that it goes on with was reached through one that is gone by then."""
    at = chain.first
    while at is not None:
        at.uses += 1
        after = at.next
        count = unlink(chain)
        new = Link(made("new"))
        new.uses += 5
        print(count, at.name, at.uses, new.name, new.uses, after is None)
        at = after


@dataclass
class Picked:
    name: str
    uses: int = 0


@dataclass
class Pair:
    left: Picked
    right: Picked


def swap(pair: Pair) -> int:
    try:
        pair.right = Picked(made("right"))
        return 1
    except ValueError:
        return 0


def pick(pair: Pair) -> None:
    picked = pair.left if ONE > 1 else pair.right
    picked.uses += 1
    print(swap(pair))
    new = Picked(made("new"))
    new.uses += 5
    print(picked.name, picked.uses, new.name, new.uses, pair.right.name)


@dataclass
class Sorted:
    name: str
    uses: int = 0


def order(items: list[Sorted]) -> None:
    def key(item: Sorted) -> str:
        item.uses += 1
        return item.name

    first = items[0]
    items.sort(key=key)
    items[:] = items[1:]
    print(first.name, first.uses, [item.name for item in items])
    first = items[0]
    del items[0]
    new = Sorted(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, len(items))


@dataclass
class Seen:
    name: str
    uses: int = 0


@dataclass
class Watcher:
    seen: Seen


class Compared:
    def __init__(self, watcher: Watcher) -> None:
        self.watcher = watcher

    def __eq__(self, other: object) -> bool:
        self.watcher.seen = Seen(made("next"))
        return True


def compare(watcher: Watcher, items: list[Compared], item: Compared) -> None:
    """The runtime asks the program whether two are equal."""
    seen = watcher.seen
    seen.uses += 1
    print(item in items)
    new = Seen(made("new"))
    new.uses += 5
    print(seen.name, seen.uses, new.name, new.uses, watcher.seen.name)


@dataclass
class Step:
    name: str
    uses: int = 0


@dataclass
class Plan:
    steps: list[Step] = field(default_factory=list)

    def each(self) -> Iterator[Step]:
        while self.steps:
            step = self.steps[0]
            yield step
            print(step.name, step.uses)


def go_on(plan: Plan, steps: Iterator[Step]) -> None:
    """The generator goes on after somebody else took it away."""
    for step in steps:
        step.uses += 1
        plan.steps.pop(0)
        new = Step(made("new"))
        new.uses += 5
        print(step.name, step.uses, new.name, new.uses)


@dataclass
class Called:
    name: str
    uses: int = 0


@dataclass
class Caller:
    called: Called
    action: Callable[[], None] | None = None


def by_function(caller: Caller) -> None:
    called = caller.called
    called.uses += 1
    if caller.action is not None:
        caller.action()
    new = Called(made("new"))
    new.uses += 5
    print(called.name, called.uses, new.name, new.uses, caller.called.name)


def act(caller: Caller) -> None:
    def replace() -> None:
        caller.called = Called(made("next"))

    caller.action = replace
    by_function(caller)


@dataclass(eq=False)
class Cleared:
    name: str
    uses: int = 0


def clear_list(items: list[Cleared]) -> None:
    first = items[0]
    first.uses += 1
    items.clear()
    new = Cleared(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, len(items))


@dataclass(eq=False)
class Sliced:
    name: str
    uses: int = 0


def clear_slice(items: list[Sliced]) -> None:
    first = items[0]
    first.uses += 1
    items[:1] = []
    new = Sliced(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, len(items))


@dataclass(eq=False)
class Worth:
    name: str
    uses: int = 0


def clear_dictionary(items: dict[str, Worth]) -> None:
    first = items["a"]
    first.uses += 1
    items.clear()
    new = Worth(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, len(items))


@dataclass(eq=False)
class Merged:
    name: str
    uses: int = 0


def merge(items: dict[str, Merged], others: dict[str, Merged]) -> None:
    first = items["a"]
    first.uses += 1
    items.update(others)
    new = Merged(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, items["a"].name)


@dataclass(eq=False)
class Member:
    name: str
    uses: int = 0


def reduce(items: set[Member]) -> None:
    first = next(iter(items))
    first.uses += 1
    items &= {Member(made("other"))}
    new = Member(made("new"))
    new.uses += 5
    print(first.name, first.uses, new.name, new.uses, len(items))


for _ in range(2):
    pop([Popped(made("popped"))])
    pop_before([Outer(Inner(made("inner")))])
    clear_list([Cleared(made("cleared"))])
    clear_slice([Sliced(made("sliced"))])
    clear_dictionary({"a": Worth(made("worth"))})
    merge({"a": Merged(made("merged"))}, {"a": Merged(made("other"))})
    reduce({Member(made("member"))})
    chain(Tree(Branch(Leaf(made("leaf")))))
    root()
    handed_on()
    variable()
    shared()
    of_class()
    circle, square = Circle(1, Edge(made("a"))), Square(Edge(made("b")), 1)
    union(circle if ONE > 1 else square, circle, square)
    union(square if ONE > 1 else circle, circle, square)
    setter(SmallBox())
    loop(Chain(Link(made("one"), Link(made("two"), Link(made("three"))))))
    pick(Pair(Picked(made("left")), Picked(made("old"))))
    order([Sorted(made("d")), Sorted(made("c")), Sorted(made("b"))])
    watcher = Watcher(Seen(made("seen")))
    compare(watcher, [Compared(watcher)], Compared(watcher))
    plan = Plan([Step(made("first")), Step(made("second"))])
    go_on(plan, plan.each())
    act(Caller(Called(made("called"))))
