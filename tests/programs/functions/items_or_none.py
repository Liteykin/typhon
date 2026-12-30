# Items of a class below for a parameter that can be left out, where an empty list takes its place.
from collections.abc import Iterable, Sequence

class Part:
    def __init__(self, size: int) -> None:
        self.size = size

class File(Part):
    pass

def total(parts: Iterable[Part] | None = None) -> int:
    size = 0
    for part in parts or []:
        size += part.size
    return size

def total_of_places(parts: Sequence[Part] | None = None) -> int:
    return sum(part.size for part in parts or ())

def total_of_some(parts: Iterable[Part] | None = None) -> int:
    return sum([part.size for part in ([] if parts is None else parts)])

print(total(), total_of_places(), total_of_some())
print(total([File(1), File(2)]), total([Part(1)]), total((File(1), File(3))), total([]))
print(total_of_places([File(1), File(2)]), total_of_places([Part(1)]), total_of_places((File(1), File(3))))
print(total_of_some([File(1), File(2)]), total_of_some([Part(1)]), total_of_some((File(1), File(3))))
