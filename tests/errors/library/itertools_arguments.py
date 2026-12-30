"""Wrong arguments for `itertools`, and iterators that are printed or kept."""

import itertools
from collections.abc import Iterator
from itertools import chain, count, combinations, islice, repeat, groupby, takewhile, accumulate, zip_longest, product, starmap, pairwise


def gen(n: int) -> Iterator[int]:
    try:
        yield n
    finally:
        print("end")


kept = chain([1], [2])
print(chain([1], [2]))
for x in chain([1], ["a"]):
    print(x)
for x in islice(gen(3), 1):
    print(x)
print(list(islice([1, 2], "a")))
print(count(1, 0.5))
for letter in count("a"):
    print(letter)
for c, d in zip(chain("de", "f"), chain("ab", "c")):
    print(c, d)
print(list(takewhile(lambda: True, [1])))
for z in combinations(5, 2):
    print(z)
print(list(accumulate(["a"], initial=0)))
print(list(zip_longest([1], ["a"], fillvalue=0)))
print(list(product([1], repeat="a")))
print(list(starmap(pow, [(2, 3)])))
print(list(islice((last := v for v in range(3)), 2)), last)
print(list(chain.from_iterable([1, 2])))
print(chain.from_iterable)
print(list(chain(1, 2)), list(islice([1])), list(pairwise(None)))
print([len(list(g)) for k, g in groupby([1, 1], 5)])
