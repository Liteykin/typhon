"""What a `frozenset` is made from, its methods, and its hash."""

VOWELS = frozenset("aeiou")
print("a" in VOWELS, "b" in VOWELS, len(VOWELS))
EMPTY: frozenset[int] = frozenset()
print(EMPTY, frozenset([3, 1, 2]), frozenset({5, 4}), frozenset(range(4)))
a = frozenset([1, 2, 3])
b = frozenset([3, 4])
print(a | b, a & b, a - b, a ^ b, a <= b, a == b, a == frozenset([3, 2, 1]), hash(a), hash(EMPTY), hash(b))
seen: dict[frozenset[int], str] = {a: "a", b: "b"}
print(seen[frozenset([4, 3])], frozenset([9]) in seen)
groups = {frozenset([i, i % 7]) for i in range(40)}
print(len(groups), groups)
print(sorted(a), list(b), [x * 2 for x in a], sum(a), max(a))
print(
    a.union([7], {8}),
    a.intersection([1]),
    a.difference([1], [2]),
    a.symmetric_difference([1, 9]),
    a.issubset(range(10)),
    a.issuperset([1]),
    a.isdisjoint([5]),
)
print(hash(frozenset(["a"])) == hash(frozenset(["a"])), bool(EMPTY), not a)
