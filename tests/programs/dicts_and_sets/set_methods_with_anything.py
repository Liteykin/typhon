"""The methods of sets with other sets, lists and dictionaries, with several at once, and in place."""

a = {1, 2, 3}
b = {3, 4}
c = {5}
print(a.union(b), a.union(b, c), a | b | c, a.union(b, [7, 8], c))
print(a.symmetric_difference(b), a.symmetric_difference([1, 9]), a.symmetric_difference({1: 2, 9: 3}))
a.symmetric_difference_update({1: "a", 10: "b"})
print(a)
a.symmetric_difference_update([1, 1, 10])
print(a)
a.symmetric_difference_update(b)
print(a, a.difference(b), a.difference(b, c), a.difference({2: 1}), a.intersection(b), a.intersection([4, 2]))
a.difference_update(b, [2])
print(a)
f = frozenset({1, 2})
print(sorted(f.union(b)), sorted(f.symmetric_difference({1: 2})), sorted(f.difference(b)), sorted(f.difference([1])))
