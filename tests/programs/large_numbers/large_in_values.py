"""Numbers beyond 64 bits while methods get values that have no header of their own."""

import sys
from dataclasses import dataclass

one = len(sys.argv)
low = -(2**63) * one


@dataclass(frozen=True)
class Near:
    """Nobody can tell which of two equal ones it is, so a list has the numbers themselves."""

    x: int
    y: int

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Near) and self.x == other.x and self.y % 5 == other.y % 5

    def __hash__(self) -> int:
        return hash(self.x)

    def __repr__(self) -> str:
        return f"{self.x}/{self.y}"

    def __lt__(self, other: "Near") -> bool:
        return self.x < other.x


nears = [Near(low + i % 4, low + i) for i in range(12)]
print(nears, nears.index(Near(low + 3, low + 8)), nears.count(Near(low + 1, low + 1)), len(set(nears)))
large = [2**64 * one]
print(nears, nears.index(Near(low + 3, low + 8)), nears.count(Near(low + 1, low + 1)), len(set(nears)))
print(sorted(nears), max(nears), {near: near.x for near in nears}[Near(low + 2, low + 2)], Near(low, 9) in nears)
print([(near, 1) for near in nears], (nears[0], 1) == (nears[8], 1), (nears[0], 1) in [(near, 1) for near in nears])
nears.append(Near(low * 4, 1))
print(nears, large, nears[12] in set(nears), nears == list(nears), nears[:3] == nears[4:7])
