"""A view of a dictionary that a generator goes over follows the dictionary."""

from collections.abc import Iterable, Iterator


def each(words: Iterable[str], count: int) -> Iterator[str]:
    for word in words:
        yield word * count


ages = {"a": 1}
names = ages.keys()
print(list(each(names, 2)), [word for word in each(names, 3)])
for word in each(names, 1):
    print(word)
ages["b"] = 2
print(list(each(names, 1)), sorted(each(names, 2), reverse=True))
