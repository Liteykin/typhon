"""A loop over a list, set or dictionary that changes needs a copy, also through a function."""

import itertools
from collections import Counter
from collections.abc import Collection, Iterable, Iterator

ages = {"ann": 3, "bob": 5}
seen = {1, 2, 3}
rows = [3, 1, 2]


def total(xs: Iterable[int]) -> int:
    result = 0
    for x in xs:
        result += x
    return result


def count(words: Iterable[str]) -> dict[str, int]:
    counts: dict[str, int] = {}
    for w in words:
        counts[w] = counts.get(w, 0) + 1
    return counts


def unique(xs: Collection[int]) -> list[int]:
    known: set[int] = set()
    out: list[int] = []
    for x in xs:
        if x % 2 not in known:
            known.add(x % 2)
            out.append(x)
    return out


def evens(xs: Iterable[int]) -> Iterator[int]:
    for x in xs:
        if x % 2 == 0:
            yield x


ages["cid"] = 9
seen.add(8)
rows.append(4)
print(total(ages.values()), count(ages), count(ages.keys()), unique(seen), unique(ages.values()))
print(total(enumerate_all := [i for i, _ in enumerate(rows)]), list(evens(seen)), enumerate_all)
for x in evens(seen):
    rows.append(x)
print(rows)
for key, group in itertools.groupby(ages.items(), key=lambda item: item[1] % 2):
    print(key, [name for name, _ in group])
for a, b in zip(ages, seen):
    print(a, b)
print(Counter(ages.values()).most_common(1), Counter(count(ages)))
ages["dan"] = 1
