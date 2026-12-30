"""What people do with frozensets in ordinary programs."""

from collections import Counter, deque
from itertools import combinations
import json


class Graph:
    def __init__(self, edges: list[tuple[str, str]]) -> None:
        self.edges: set[frozenset[str]] = {frozenset(edge) for edge in edges}

    def has(self, a: str, b: str) -> bool:
        return frozenset((a, b)) in self.edges

    def neighbors(self, node: str) -> frozenset[str]:
        found: set[str] = set()
        for edge in self.edges:
            if node in edge:
                found |= edge - {node}
        return frozenset(found)


g = Graph([("a", "b"), ("b", "c"), ("a", "b"), ("c", "a")])
print(len(g.edges), g.has("b", "a"), g.has("a", "z"), sorted(g.neighbors("a")))

pairs = Counter(frozenset(pair) for pair in combinations([1, 2, 3, 2, 1], 2))
print(pairs.most_common(2))
print(sorted(sorted(pair) for pair in pairs))


def power(items: frozenset[int]) -> set[frozenset[int]]:
    if not items:
        return {frozenset()}
    first = min(items)
    rest = power(items - {first})
    return rest | {some | {first} for some in rest}


print(len(power(frozenset(range(8)))), sorted(map(len, power(frozenset([1, 2, 3])))))
seen: set[tuple[int, frozenset[int]]] = set()
queue = deque([(0, frozenset[int]())])
while queue:
    state = queue.popleft()
    if state in seen:
        continue
    seen.add(state)
    at, keys = state
    if at < 4:
        queue.append((at + 1, keys))
        queue.append((at + 1, keys | {at}))
print(len(seen), max(len(keys) for _, keys in seen))
print(json.dumps(sorted(frozenset([3, 1]))))
a, b = frozenset([1, 2]), frozenset([2, 1])
print(a is b, a == b, a != b, len({a, b}), {a: 1}[b])
print(f"{a}", str(b), repr(a), [a], (a, 1), a.copy() is a, frozenset(a) is a)
match 5:
    case x if x in frozenset({5, 6}):
        print("in")
    case _:
        print("out")
