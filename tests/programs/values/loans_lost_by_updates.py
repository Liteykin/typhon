"""A list, a dictionary or a set gets an update while an object from there is still in use. The function that does this uses
one itself, and so does its caller, which only knows what the call can take away. Each update has a function of its own,
so that nothing else in it can take the object away. The `Any` and the unions have to be seen through.

A `try` keeps each function a call."""

import sys
from dataclasses import dataclass
from typing import Any

ONE = len(sys.argv)


@dataclass(eq=False)
class Node:
    name: str
    uses: int = 0


def node(name: str) -> Node:
    """An object with a text that isn't a part of the program."""
    return Node(name * ONE + str(ONE))


others = {"a": node("other")}


def show(way: str, first: Node, count: int) -> None:
    """New objects use the memory of those that are gone."""
    new = [node("new") for _ in range(3)]
    first.uses += 1
    print(way, first.name, first.uses, count, new[0].name)


def times(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            times(nodes, nodes, False)
            show("times", first, len(nodes))
        else:
            first = same[0]
            same *= 0
            show("times here", first, len(same))
    except KeyError:
        print("not there")


def times_union(nodes: list[Node], same: list[Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            times_union(nodes, nodes, False)
            show("times union", first, len(nodes))
        elif same is not None:
            same *= 0
    except KeyError:
        print("not there")


def twice(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            twice(nodes, nodes, False)
            show("twice", first, len(nodes))
        else:
            first = same[0]
            same += same
            show("twice here", first, len(same))
    except KeyError:
        print("not there")


def twice_any(nodes: list[Node], same: Any, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            twice_any(nodes, nodes, False)
            show("twice any", first, len(nodes))
        else:
            same += same
    except KeyError:
        print("not there")


def twice_union(nodes: list[Node], same: list[Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            twice_union(nodes, nodes, False)
            show("twice union", first, len(nodes))
        elif same is not None:
            same += same
    except KeyError:
        print("not there")


def delete(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            delete(nodes, nodes, False)
            show("delete", first, len(nodes))
        else:
            first = same[0]
            del same[0]
            show("delete here", first, len(same))
    except KeyError:
        print("not there")


def delete_any(nodes: list[Node], same: Any, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            delete_any(nodes, nodes, False)
            show("delete any", first, len(nodes))
        else:
            del same[0]
    except KeyError:
        print("not there")


def delete_union(nodes: list[Node], same: list[Node] | dict[int, Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            delete_union(nodes, nodes, False)
            show("delete union", first, len(nodes))
        else:
            del same[0]
    except KeyError:
        print("not there")


def delete_slice(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            delete_slice(nodes, nodes, False)
            show("delete slice", first, len(nodes))
        else:
            first = same[0]
            del same[:1]
            show("delete slice here", first, len(same))
    except KeyError:
        print("not there")


def delete_slice_union(nodes: list[Node], same: list[Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            delete_slice_union(nodes, nodes, False)
            show("delete slice union", first, len(nodes))
        elif same is not None:
            del same[:1]
    except KeyError:
        print("not there")


def replace(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            replace(nodes, nodes, False)
            show("replace", first, len(nodes))
        else:
            first = same[0]
            same[0] = node("other")
            show("replace here", first, len(same))
    except KeyError:
        print("not there")


def replace_slice(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            replace_slice(nodes, nodes, False)
            show("replace slice", first, len(nodes))
        else:
            first = same[0]
            same[:1] = []
            show("replace slice here", first, len(same))
    except KeyError:
        print("not there")


def replace_slice_union(nodes: list[Node], same: list[Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            replace_slice_union(nodes, nodes, False)
            show("replace slice union", first, len(nodes))
        elif same is not None:
            same[:1] = []
    except KeyError:
        print("not there")


def clear(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            clear(nodes, nodes, False)
            show("clear", first, len(nodes))
        else:
            first = same[0]
            same.clear()
            show("clear here", first, len(same))
    except KeyError:
        print("not there")


def clear_any(nodes: list[Node], same: Any, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            clear_any(nodes, nodes, False)
            show("clear any", first, len(nodes))
        else:
            same.clear()
    except KeyError:
        print("not there")


def clear_union(nodes: list[Node], same: list[Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            clear_union(nodes, nodes, False)
            show("clear union", first, len(nodes))
        elif same is not None:
            same.clear()
    except KeyError:
        print("not there")


def pop(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            pop(nodes, nodes, False)
            show("pop", first, len(nodes))
        else:
            first = same[0]
            same.pop(0)
            show("pop here", first, len(same))
    except KeyError:
        print("not there")


def remove(nodes: list[Node], same: list[Node], again: bool) -> None:
    try:
        if again:
            first = nodes[0]
            remove(nodes, nodes, False)
            show("remove", first, len(nodes))
        else:
            first = same[0]
            same.remove(same[0])
            show("remove here", first, len(same))
    except KeyError:
        print("not there")


def merge(nodes: dict[str, Node], same: dict[str, Node], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            merge(nodes, nodes, False)
            show("merge", first, len(nodes))
        else:
            first = same["a"]
            same |= others
            show("merge here", first, len(same))
    except KeyError:
        print("not there")


def merge_any(nodes: dict[str, Node], same: Any, again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            merge_any(nodes, nodes, False)
            show("merge any", first, len(nodes))
        else:
            same |= others
    except KeyError:
        print("not there")


def merge_union(nodes: dict[str, Node], same: dict[str, Node] | None, again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            merge_union(nodes, nodes, False)
            show("merge union", first, len(nodes))
        elif same is not None:
            same |= others
    except KeyError:
        print("not there")


def delete_value(nodes: dict[str, Node], same: dict[str, Node], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            delete_value(nodes, nodes, False)
            show("delete value", first, len(nodes))
        else:
            first = same["a"]
            del same["a"]
            show("delete value here", first, len(same))
    except KeyError:
        print("not there")


def delete_value_any(nodes: dict[str, Node], same: Any, again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            delete_value_any(nodes, nodes, False)
            show("delete value any", first, len(nodes))
        else:
            del same["a"]
    except KeyError:
        print("not there")


def delete_value_union(nodes: dict[str, Node], same: dict[str, Node] | dict[str, int], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            delete_value_union(nodes, nodes, False)
            show("delete value union", first, len(nodes))
        else:
            del same["a"]
    except KeyError:
        print("not there")


def replace_value(nodes: dict[str, Node], same: dict[str, Node], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            replace_value(nodes, nodes, False)
            show("replace value", first, len(nodes))
        else:
            first = same["a"]
            same["a"] = node("other")
            show("replace value here", first, len(same))
    except KeyError:
        print("not there")


def update(nodes: dict[str, Node], same: dict[str, Node], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            update(nodes, nodes, False)
            show("update", first, len(nodes))
        else:
            first = same["a"]
            same.update(others)
            show("update here", first, len(same))
    except KeyError:
        print("not there")


def pop_value(nodes: dict[str, Node], same: dict[str, Node], again: bool) -> None:
    try:
        if again:
            first = nodes["a"]
            pop_value(nodes, nodes, False)
            show("pop value", first, len(nodes))
        else:
            first = same["a"]
            same.pop("a")
            show("pop value here", first, len(same))
    except KeyError:
        print("not there")


def delete_key(nodes: dict[Node, int], same: dict[Node, int], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                delete_key(nodes, nodes, False)
                show("delete key", first, len(nodes))
                break
        else:
            for first in same:
                del same[next(iter(same))]
                show("delete key here", first, len(same))
                break
    except KeyError:
        print("not there")


def delete_key_any(nodes: dict[Node, int], same: Any, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                delete_key_any(nodes, nodes, False)
                show("delete key any", first, len(nodes))
                break
        else:
            del same[next(iter(same))]
    except KeyError:
        print("not there")


def delete_key_union(nodes: dict[Node, int], same: dict[Node, int] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                delete_key_union(nodes, nodes, False)
                show("delete key union", first, len(nodes))
                break
        elif same is not None:
            del same[next(iter(same))]
    except KeyError:
        print("not there")


def pop_item(nodes: dict[Node, int], same: dict[Node, int], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                pop_item(nodes, nodes, False)
                show("pop item", first, len(nodes))
                break
        else:
            for first in same:
                same.popitem()
                show("pop item here", first, len(same))
                break
    except KeyError:
        print("not there")


def clear_table(nodes: dict[Node, int], same: dict[Node, int], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                clear_table(nodes, nodes, False)
                show("clear table", first, len(nodes))
                break
        else:
            for first in same:
                same.clear()
                show("clear table here", first, len(same))
                break
    except KeyError:
        print("not there")


def clear_table_any(nodes: dict[Node, int], same: Any, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                clear_table_any(nodes, nodes, False)
                show("clear table any", first, len(nodes))
                break
        else:
            same.clear()
    except KeyError:
        print("not there")


def clear_table_union(nodes: dict[Node, int], same: dict[Node, int] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                clear_table_union(nodes, nodes, False)
                show("clear table union", first, len(nodes))
                break
        elif same is not None:
            same.clear()
    except KeyError:
        print("not there")


def unite(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                unite(nodes, nodes, False)
                show("unite", first, len(nodes))
                break
        else:
            for first in same:
                same |= {node("other")}
                show("unite here", first, len(same))
                break
    except KeyError:
        print("not there")


def unite_union(nodes: set[Node], same: set[Node] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                unite_union(nodes, nodes, False)
                show("unite union", first, len(nodes))
                break
        elif same is not None:
            same |= {node("other")}
    except KeyError:
        print("not there")


def common(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                common(nodes, nodes, False)
                show("common", first, len(nodes))
                break
        else:
            for first in same:
                same &= {node("other")}
                show("common here", first, len(same))
                break
    except KeyError:
        print("not there")


def common_union(nodes: set[Node], same: set[Node] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                common_union(nodes, nodes, False)
                show("common union", first, len(nodes))
                break
        elif same is not None:
            same &= {node("other")}
    except KeyError:
        print("not there")


def less(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                less(nodes, nodes, False)
                show("less", first, len(nodes))
                break
        else:
            for first in same:
                same -= same
                show("less here", first, len(same))
                break
    except KeyError:
        print("not there")


def less_union(nodes: set[Node], same: set[Node] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                less_union(nodes, nodes, False)
                show("less union", first, len(nodes))
                break
        elif same is not None:
            same -= same
    except KeyError:
        print("not there")


def either(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                either(nodes, nodes, False)
                show("either", first, len(nodes))
                break
        else:
            for first in same:
                same ^= same
                show("either here", first, len(same))
                break
    except KeyError:
        print("not there")


def either_union(nodes: set[Node], same: set[Node] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                either_union(nodes, nodes, False)
                show("either union", first, len(nodes))
                break
        elif same is not None:
            same ^= same
    except KeyError:
        print("not there")


def discard(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                discard(nodes, nodes, False)
                show("discard", first, len(nodes))
                break
        else:
            for first in same:
                same.discard(next(iter(same)))
                show("discard here", first, len(same))
                break
    except KeyError:
        print("not there")


def intersect(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                intersect(nodes, nodes, False)
                show("intersect", first, len(nodes))
                break
        else:
            for first in same:
                same.intersection_update({node("other")})
                show("intersect here", first, len(same))
                break
    except KeyError:
        print("not there")


def clear_group(nodes: set[Node], same: set[Node], again: bool) -> None:
    try:
        if again:
            for first in nodes:
                clear_group(nodes, nodes, False)
                show("clear group", first, len(nodes))
                break
        else:
            for first in same:
                same.clear()
                show("clear group here", first, len(same))
                break
    except KeyError:
        print("not there")


def clear_group_union(nodes: set[Node], same: set[Node] | None, again: bool) -> None:
    try:
        if again:
            for first in nodes:
                clear_group_union(nodes, nodes, False)
                show("clear group union", first, len(nodes))
                break
        elif same is not None:
            same.clear()
    except KeyError:
        print("not there")


for again in True, False:
    times([node("a"), node("b")], [node("a"), node("b")], again)
    times_union([node("a"), node("b")], [node("a"), node("b")], again)
    twice([node("a"), node("b")], [node("a"), node("b")], again)
    twice_any([node("a"), node("b")], [node("a"), node("b")], again)
    twice_union([node("a"), node("b")], [node("a"), node("b")], again)
    delete([node("a"), node("b")], [node("a"), node("b")], again)
    delete_any([node("a"), node("b")], [node("a"), node("b")], again)
    delete_union([node("a"), node("b")], [node("a"), node("b")], again)
    delete_slice([node("a"), node("b")], [node("a"), node("b")], again)
    delete_slice_union([node("a"), node("b")], [node("a"), node("b")], again)
    replace([node("a"), node("b")], [node("a"), node("b")], again)
    replace_slice([node("a"), node("b")], [node("a"), node("b")], again)
    replace_slice_union([node("a"), node("b")], [node("a"), node("b")], again)
    clear([node("a"), node("b")], [node("a"), node("b")], again)
    clear_any([node("a"), node("b")], [node("a"), node("b")], again)
    clear_union([node("a"), node("b")], [node("a"), node("b")], again)
    pop([node("a"), node("b")], [node("a"), node("b")], again)
    remove([node("a"), node("b")], [node("a"), node("b")], again)
    merge({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    merge_any({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    merge_union({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    delete_value({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    delete_value_any({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    delete_value_union({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    replace_value({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    update({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    pop_value({"a": node("a"), "b": node("b")}, {"a": node("a"), "b": node("b")}, again)
    delete_key({node("a"): 1}, {node("a"): 1}, again)
    delete_key_any({node("a"): 1}, {node("a"): 1}, again)
    delete_key_union({node("a"): 1}, {node("a"): 1}, again)
    pop_item({node("a"): 1}, {node("a"): 1}, again)
    clear_table({node("a"): 1}, {node("a"): 1}, again)
    clear_table_any({node("a"): 1}, {node("a"): 1}, again)
    clear_table_union({node("a"): 1}, {node("a"): 1}, again)
    unite({node("a")}, {node("a")}, again)
    unite_union({node("a")}, {node("a")}, again)
    common({node("a")}, {node("a")}, again)
    common_union({node("a")}, {node("a")}, again)
    less({node("a")}, {node("a")}, again)
    less_union({node("a")}, {node("a")}, again)
    either({node("a")}, {node("a")}, again)
    either_union({node("a")}, {node("a")}, again)
    discard({node("a")}, {node("a")}, again)
    intersect({node("a")}, {node("a")}, again)
    clear_group({node("a")}, {node("a")}, again)
    clear_group_union({node("a")}, {node("a")}, again)
