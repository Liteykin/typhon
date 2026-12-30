"""`itertools` with generators, sets, dictionaries, ranges and own classes."""

from collections.abc import Iterator
from itertools import chain, combinations, compress, cycle, groupby, islice, permutations, tee, zip_longest


class Two:
    def __iter__(self) -> Iterator[int]:
        yield 1
        yield 2


def noisy(n: int) -> Iterator[int]:
    for i in range(n):
        print("give", i)
        yield i


print(list(chain(range(2), noisy(1), [4], Two(), {5, 5}, {6: 1})))
for x in chain([7], noisy(3)):
    print(x)
    if x == 1:
        break
print(list(zip_longest([1, 2], noisy(3), fillvalue="-")))
print(list(zip_longest([1, 2], [3])), list(zip_longest(range(3), Two(), [4], fillvalue=0)))
rows = [[1], [2, 3], []]
print(list(zip_longest(*rows)), list(zip_longest(*rows, fillvalue=-1)))
for data in (noisy(3), {1: 2, 3: 4}, Two()):
    a, b = tee(data)
    print(next(a), list(b), list(a))
print(list(islice(cycle(noisy(2)), 5)), list(islice(cycle({3}), 2)), list(islice(cycle(Two()), 3)))
for key, group in groupby(noisy(4), lambda n: n // 2):
    print(key, list(group))
print([(key, len(list(group))) for key, group in groupby(c for c in "aabccc")])
print(list(compress(noisy(3), [1, 0, 1])), list(compress("abc", Two())), list(compress([5, 6], (n for n in [0, 1]))))
xs = [1, 2, 3]
both = [permutations(xs, 2), combinations(xs, 2)]
xs.append(4)
print([len(list(kept)) for kept in both])
