"""`frozenset` as a constant, a field, a key and an operand next to a `set`."""

from dataclasses import dataclass
from typing import Final, FrozenSet

STOP: Final[frozenset[str]] = frozenset({"the", "a"})
OLD: FrozenSet[int] = frozenset((1, 2))


@dataclass(frozen=True)
class Rule:
    name: str
    needs: frozenset[int] = frozenset()


def count(words: list[str], skip: frozenset[str] = STOP) -> int:
    return sum(1 for word in words if word not in skip)


print(count("the cat sat on a mat".split()), count(["a", "b"], frozenset()))
rules = {Rule("x", frozenset([1, 2])), Rule("x", frozenset([2, 1])), Rule("y")}
print(len(rules), Rule("y"), Rule("z", OLD))
a = frozenset(range(6))
s = {4, 5, 6, 7}
print(a | s, a & s, a - s, a ^ s)
print(s | a, s & a, s - a, s ^ a)
print(a == {0, 1, 2, 3, 4, 5}, a >= {1}, a > {1, 9}, a <= s, a < set(range(9)))
print({1, 2} == OLD, {1, 2} <= a, {1} != OLD)
s |= a
print(s)
s.update(OLD)
s -= OLD
print(s, sorted(OLD, reverse=True), set(OLD), list(OLD), tuple(sorted(a)))
print(isinstance(OLD, frozenset), isinstance(OLD, set), len(OLD.union(s, [100])))


def closure(edges: dict[int, set[int]], start: frozenset[int]) -> frozenset[int]:
    seen = set(start)
    todo = list(start)
    while todo:
        at = todo.pop()
        for to in edges.get(at, set()):
            if to not in seen:
                seen.add(to)
                todo.append(to)
    return frozenset(seen)


states: dict[frozenset[int], int] = {}
edges = {1: {2, 3}, 3: {4}, 5: {1}}
for i in range(1, 6):
    states.setdefault(closure(edges, frozenset([i])), i)
print(states)
print({k: v for k, v in states.items() if 4 in k})
x: frozenset[int] | None = None
print(x or OLD)
for item in OLD:
    print(item, end=" ")
print(min(a), {frozenset[int](): 1}, frozenset("hello") == set("hello"))
print(
    frozenset([1.5, 2.5]) ,
    hash(frozenset([1.5, 2.5, -1.0])),
    hash(frozenset([True])),
    hash(frozenset([(1, 2), (3, 4)])),
)
print(hash(frozenset([frozenset([1]), frozenset([2])])), hash(frozenset(range(1000))))
