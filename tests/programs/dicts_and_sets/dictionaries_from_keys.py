"""`dict.fromkeys`: the same value for every key."""

import math
import string
import sys

NOTHING = object()


class Pairs[T]:
    def __init__(self, left: set[T]) -> None:
        self.other: dict[T, T | object] = dict.fromkeys(left, NOTHING)


class Graph:
    def __init__(self, edges: dict[str, list[str]]) -> None:
        self.edges = edges
        self.start = 7
        self.owner: dict[str, str | None] = dict.fromkeys(edges)
        self.distance = dict.fromkeys(edges, math.inf)

    def counts(self) -> dict[str, int]:
        counts = dict.fromkeys(self.edges, 0)
        for others in self.edges.values():
            for other in others:
                counts[other] += 1
        return counts


def squared(number: int) -> int:
    print("computed", number)
    return number * number


one = len(sys.argv)
graph = Graph({"a": ["b", "c"], "b": ["c"], "c": []})
graph.owner["b"] = "me"
print([other is NOTHING for other in Pairs({one, 2}).other.values()])
graph.distance["c"] = one / 2
print(graph.counts(), graph.owner, graph.distance)
print(dict.fromkeys([3, 1, 3, 2]), list(dict.fromkeys([3, 1, 3, 2])), sorted(dict.fromkeys("hello")))
print("".join(dict.fromkeys("mississippi")), len(dict.fromkeys(range(one * 5))))
for letter in dict.fromkeys(string.ascii_lowercase[:3 * one], -1):
    print(letter, end=" ")

# All of them share one list, which is made only once.
shared = dict.fromkeys(["x", "y"], [one])
shared["x"].append(2)
print(shared, shared["x"] is shared["y"])
print(dict.fromkeys(range(3), squared(one + 2)), dict.fromkeys((), squared(one)))
print(dict.fromkeys((word.upper() for word in ("b", "a", "b")), graph.start), dict.fromkeys({one: 2}, "z"))
pairs: dict[tuple[int, int], bool] = dict.fromkeys([(1, one), (2, one)], False)
pairs[2, one] = True
print(pairs, dict.fromkeys("ab", (one, 2.5)),)


def letters(graph: Graph) -> str:
    graph.start += 1
    return "abc"


# The value is read before the keys are gone over, and after they are computed.
print(dict.fromkeys(letters(graph), graph.start))
print(dict.fromkeys((letters(graph) + str(n) for n in range(3)), graph.start), graph.start)
print(dict.fromkeys(word[:one] for word in ["ab", "b", "ac"]), list(dict.fromkeys((n % 3 for n in range(9)), 0)))
print(dict.fromkeys(["a", *"bc"], (one if one > 5 else 2)), dict.fromkeys(sorted({one, 5}), one > 0))
print(dict.fromkeys([one], -2), dict.fromkeys(["x"], ""), dict.fromkeys({1.5}, True))
