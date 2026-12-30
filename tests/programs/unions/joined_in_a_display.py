"""What a list has inside when its items are lists, sets and dictionaries of different types."""

import sys

many = len(sys.argv) > 0
print([[], [1]], [[1], []], [{1}, set()], [set(), {"a"}], [{}, {1: "a"}], [{1: []}, {2: [5]}])
xs = [] if many else [1]
ys = {} if many else {"a": [1]}
zs = {1} if many else set()
xs.append(5)
ys["b"] = [2]
zs.add(7)
print(xs, ys, zs, [None, 1], [1, None, "a"], [(1, "a"), (2, None)], [[None], [1]])
