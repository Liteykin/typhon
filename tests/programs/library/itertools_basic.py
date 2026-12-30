"""Every function of `itertools` once."""

import itertools
from itertools import *

for t in product([1, 2], "ab"):
    print(t)
for x, y in combinations([1, 2, 3, 4], 2):
    print(x, y)
print(list(combinations("abcd", 3)), list(combinations([1, 2, 3, 4, 5], 4)))
print(list(permutations([1, 2, 3])), list(permutations("abc", 2)), list(permutations(range(4), 3)))
print(list(combinations_with_replacement("ab", 3)), list(combinations_with_replacement("abc", 2)))
print(
    list(product([0, 1], repeat=3)),
    list(product([1], [2], [3])),
    list(product("ab")),
    list(product([1], [2], repeat=2)),
)
print(
    list(chain.from_iterable([[1], [2, 3]])),
    list(itertools.chain.from_iterable(["ab", "c"])),
    list(chain.from_iterable([(1, 2), (3, 4)])),
    sum(chain.from_iterable([x, x + 1] for x in range(3))),
)
print(list(starmap(lambda a, b: a * b, [(1, 2), (3, 4)])), list(starmap(max, [(1, 2), (4, 3)])))
print(list(pairwise([1, 2, 3])), list(pairwise("a")), list(pairwise("abc")))
print(list(batched("abcdefg", 3)), [len(b) for b in batched(range(10), 4)])
print(
    list(accumulate([1, 2, 3])),
    list(accumulate([1, 2, 3], lambda a, b: a * b)),
    list(accumulate([1, 2], initial=10)),
    list(accumulate([1, 5, 2], max)),
    list(accumulate([1, 2], lambda text, n: text + str(n), initial="")),
)
print(
    list(zip_longest([1, 2, 3], "ab")),
    list(zip_longest([1], [2, 3], fillvalue=0)),
    list(zip_longest("ab", "c", "def", fillvalue="-")),
    list(zip_longest([1], ["a"], [2.5, 3.5])),
)
c = count(5)
print(next(c), next(c), [x for x in islice(c, 3)], next(c))
print(list(islice(count(0.5, 0.25), 3)), list(repeat("x", 3)), list(islice(repeat(1), 2)), list(islice(cycle("ab"), 5)))
for key, group in groupby([1, 1, 2, 3, 3]):
    print(key, list(group))
for key2, group2 in groupby(["apple", "avocado", "banana", "cherry", "chili"], key=lambda w: w[0]):
    print(key2, [w.upper() for w in group2])
print(
    list(compress("abcdef", [1, 0, 1, 0, 1, 1])),
    list(filterfalse(lambda n: n % 2, range(6))),
    list(filterfalse(None, [0, 1, 2, 0])),
    list(compress([1, 2, 3], [True])),
)
