"""The containers of the library give objects away while they are still in use. Their own code moves items out of lists,
which the function that has the object on loan only sees through the calls.

A `try` keeps each function a call, and new objects use the memory of those that are gone."""

import heapq
import sys
from collections import ChainMap, OrderedDict, UserDict, UserList, defaultdict, deque
from collections.abc import Callable, Iterator
from dataclasses import dataclass

ONE = len(sys.argv)


@dataclass(eq=False)
class Node:
    name: str
    uses: int = 0

    def __lt__(self, other: "Node") -> bool:
        return self.name < other.name


def node(name: str) -> Node:
    """An object with a text that isn't a part of the program."""
    return Node(name * ONE + str(ONE))


def nodes() -> list[Node]:
    return [node("a"), node("b"), node("c")]


def table() -> dict[str, Node]:
    return {"a": node("a"), "b": node("b"), "c": node("c")}


def show(way: str, first: Node, count: int) -> None:
    new = [node("new") for _ in range(3)]
    first.uses += 1
    print(way, first.name, first.uses, count, new[0].name)


def pop_left(items: deque[Node]) -> None:
    try:
        items.popleft()
    except IndexError:
        print("empty")


def pop_right(items: deque[Node]) -> None:
    try:
        items.pop()
    except IndexError:
        print("empty")


def clear(items: deque[Node]) -> None:
    try:
        items.clear()
    except IndexError:
        print("empty")


def remove(items: deque[Node]) -> None:
    try:
        del items[0]
    except IndexError:
        print("empty")


def push_out(items: deque[Node]) -> None:
    """A deque that is full loses what is at its other end."""
    try:
        items.append(node("d"))
    except IndexError:
        print("empty")


def replace(items: deque[Node]) -> None:
    try:
        items[0] = node("e")
    except IndexError:
        print("empty")


def with_deque(way: str, items: deque[Node], lose: Callable[[deque[Node]], None]) -> None:
    first = items[0]
    lose(items)
    show(way, first, len(items))


def deque_by_name(items: deque[Node]) -> None:
    first = items[0]
    pop_left(items)
    show("pop left", first, len(items))
    last = items[-1]
    pop_right(items)
    show("pop right", last, len(items))
    left = items[0]
    clear(items)
    show("clear", left, len(items))


def deque_more(items: deque[Node]) -> None:
    first = items[0]
    remove(items)
    show("remove", first, len(items))
    first = items[0]
    replace(items)
    show("replace", first, len(items))


def deque_full(items: deque[Node]) -> None:
    first = items[0]
    push_out(items)
    show("push out", first, len(items))


def lose_list(items: deque[list[int]]) -> None:
    try:
        items.popleft()
    except IndexError:
        print("empty")


def deque_of_lists(items: deque[list[int]]) -> None:
    first = items[0]
    lose_list(items)
    new = [[9] * 3 for _ in range(3)]
    first.append(4)
    print("list", first, len(items), new[0])


def lose_text(items: deque[str]) -> None:
    try:
        items.popleft()
    except IndexError:
        print("empty")


def deque_of_texts(items: deque[str]) -> None:
    first = items[0]
    lose_text(items)
    new = [f"other text number {number}" for number in range(3)]
    print("text", first, len(items), new[0])


def pop_item(known: OrderedDict[str, Node]) -> None:
    try:
        known.popitem(last=False)
    except KeyError:
        print("empty")


def pop_key(known: OrderedDict[str, Node]) -> None:
    try:
        known.pop("b")
    except KeyError:
        print("empty")


def set_key(known: OrderedDict[str, Node]) -> None:
    try:
        known["c"] = node("d")
    except KeyError:
        print("empty")


def ordered(known: OrderedDict[str, Node]) -> None:
    first = known["a"]
    pop_item(known)
    show("pop item", first, len(known))
    second = known["b"]
    pop_key(known)
    show("pop key", second, len(known))
    third = known["c"]
    set_key(known)
    show("set key", third, len(known))


def drop_default(known: defaultdict[str, Node]) -> None:
    try:
        del known["a"]
    except KeyError:
        print("empty")


def default(known: defaultdict[str, Node]) -> None:
    first = known["a"]
    drop_default(known)
    show("default", first, len(known))


def drop_user(known: UserDict[str, Node], items: UserList[Node]) -> None:
    try:
        known.pop("a")
        items.pop(0)
    except KeyError:
        print("empty")


def user(known: UserDict[str, Node], items: UserList[Node]) -> None:
    first, other = known["a"], items[0]
    drop_user(known, items)
    show("user dict", first, len(known))
    show("user list", other, len(items))


def drop_chain(known: ChainMap[str, Node]) -> None:
    try:
        known.pop("a")
    except KeyError:
        print("empty")


def chain(known: ChainMap[str, Node]) -> None:
    first = known["a"]
    drop_chain(known)
    show("chain", first, len(known))


def drop_heap(items: list[Node]) -> None:
    try:
        heapq.heappop(items)
    except IndexError:
        print("empty")


def heap(items: list[Node]) -> None:
    first = items[0]
    drop_heap(items)
    show("heap", first, len(items))


def each(items: list[Node]) -> Iterator[int]:
    while items:
        items.pop(0)
        yield len(items)


def go_on(steps: Iterator[int]) -> int:
    try:
        return next(steps)
    except StopIteration:
        return -1


def generator(items: list[Node], steps: Iterator[int]) -> None:
    first = items[0]
    left = go_on(steps)
    show("generator", first, left)


def either(items: list[Node], is_new: bool) -> None:
    """The one that goes away came from the list in one way, and is new in the other."""
    first = items[0]
    gone = node("z") if is_new else items.pop(0)
    size = len(gone.name)
    gone = node("y")
    show("either", first, size + len(gone.name))


deque_by_name(deque(nodes()))
deque_more(deque(nodes()))
deque_full(deque(nodes(), maxlen=3))
for way, lose in {"function": pop_left, "other": clear}.items():
    with_deque(way, deque(nodes()), lose)
deque_of_lists(deque([[number] * 3 for number in range(3)]))
deque_of_texts(deque([f"a rather long text {number}" for number in range(3)]))
ordered(OrderedDict(table()))
default(defaultdict(lambda: node("x"), table()))
user(UserDict(table()), UserList(nodes()))
chain(ChainMap(table(), {"d": node("d")}))
heap(nodes())
counted = nodes()
generator(counted, each(counted))
either(nodes(), False)
either(nodes(), True)
