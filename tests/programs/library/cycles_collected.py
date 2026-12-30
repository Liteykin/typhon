"""Objects that only have each other go away when the program asks for it."""

import gc
import sys


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.other: "Node | None" = None
        self.items: list["Node"] = []

    def __del__(self) -> None:
        print("end of", self.name)


def pair(first: str, second: str) -> None:
    a, b = Node(first), Node(second)
    a.other, b.other = b, a


gc.disable()
n = len(sys.argv)
pair("a", "b")
print("made")
gc.collect()
print("collected")
kept = Node("kept")
kept.items = [kept, Node("inside")] * n
gc.collect()
print("still there", len(kept.items))
kept.items[1].other = kept
kept = Node("new")
print("replaced")
gc.collect(0)
gc.collect(generation=2)
print("collected")
for number in range(3 * n):
    pair(f"x{number}", f"y{number}")
gc.collect()
gc.enable()
print(gc.isenabled(), gc.garbage, gc.get_threshold())
