"""Many types: lists, dictionaries and tuples of many classes."""

from dataclasses import dataclass

total = 0


# Repeated:
@dataclass
class Part_0:
    size: int


def by_name_0(parts: list[Part_0]) -> dict[str, tuple[Part_0, int]]:
    return {str(part.size): (part, part.size) for part in parts}


total += len(by_name_0([Part_0(0), Part_0(1)]))
# Once:
print(total)
