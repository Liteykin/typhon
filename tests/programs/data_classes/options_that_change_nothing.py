"""Options of `field` that say what happens anyway, and fields that take more than a list."""

from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field


@dataclass
class Plain:
    size: int = field(init=True, default=3)
    parts: list[int] = field(default_factory=list, kw_only=False, hash=False, repr=True, compare=True)


@dataclass
class Wide:
    some: Iterable[int] | None = None
    others: Sequence[int] | Iterable[int] = ()


print(Plain(), Plain(1, [2]), Plain(3) == Plain())
print(sum(Wide([1, 2]).some or []), sum(Wide(others=[4]).others), sum(Wide((5, 6)).some or ()))
