"""Functions and classes of the library that go over an enum itself."""

import heapq
from collections import deque, Counter
from enum import Enum, IntEnum, StrEnum, Flag, auto
from functools import partial
from itertools import cycle, islice, chain, product, pairwise, batched, combinations, permutations, zip_longest, groupby, tee, takewhile, compress
from typing import cast


class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3
    ROUGE = 1


class Level(IntEnum):
    LOW = 1
    HIGH = 5


class Name(StrEnum):
    ANN = auto()
    BOB = auto()


class Mode(Flag):
    READ = 1
    WRITE = 2
    BOTH = 3


c = cycle(Color)
print(next(c), next(c), next(c), next(c))
print(list(islice(Color, 1)), list(islice(Color, 1, 3)), list(product(Color, Level)), list(product(Level, repeat=2)))
print(list(chain(Color, Color)), list(pairwise(Color)))
print(deque(Color), deque(Color, 2), Counter(Color))
print(dict.fromkeys(Color, 0), dict.fromkeys(Color))
print(list(map(str, Color)), [*map(lambda x: x.name, Name)], "".join(s.value for s in Name), ", ".join(Name))
print(list(batched(Color, 2)), list(combinations(Color, 2)), len(list(permutations(Color))))
print(list(zip_longest(Color, Level)))
print([(k, list(g)) for k, g in groupby(Color, key=lambda x: x.value % 2)])
print(sum(Level), max(Level), min(Name))
print(heapq.nlargest(1, Level), heapq.nsmallest(1, Name))
print(list(takewhile(lambda x: x is not Color.BLUE, Color)), list(compress(Color, [1, 0, 1])), list(filter(None, Color)))
make = partial(Color, 1)
print(make(), cast(Color, Color.RED), list(map(Color, [1, 2])))
print(list(Mode), list(cycle(Mode).__class__.__name__), Counter(Mode))
print(set(Color) == {*Color}, frozenset(Color) == frozenset(list(Color)), {Color.RED}.union(Color) == set(Color), {Color.RED}.issubset(Color))
d = deque([Color.RED])
d.extend(Color)
d.extendleft(Color)
print(d)
xs = [Color.RED]
xs += Color
xs[1:2] = Color
print(xs)
count2 = Counter([Color.RED])
count2.update(Color)
count2.subtract(Color)
print(count2, list(enumerate(Color, 5)), list(zip(Color, Level, strict=False)), list(reversed(Color)), sorted(Name), tuple(Level), any(Level), all(Mode))
first, second = tee(Color)
print(next(first), list(second))
