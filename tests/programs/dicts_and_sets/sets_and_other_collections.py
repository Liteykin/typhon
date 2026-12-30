"""The methods of a set take dictionaries, lists and other sets."""


def compare(some: set[int], others: set[int], names: dict[int, str]) -> None:
    print(sorted(some.union(others, names, [9])), sorted(some.symmetric_difference(others)))
    print(sorted(some.symmetric_difference(names)))
    some.symmetric_difference_update(names)
    print(sorted(some))
    some.symmetric_difference_update(others)
    print(sorted(some), sorted(some.difference(others, names)), sorted(some.intersection(names)))
    some.difference_update(names, others)
    print(sorted(some), some.isdisjoint(names), some.issubset(others), some.issuperset([1]))


compare({1, 2, 3}, {3, 4}, {4: "a", 5: "b", 1: "c"})
print(frozenset([1, 2]).symmetric_difference({2: 3}), sorted({1}.symmetric_difference([1, 1, 2])))
