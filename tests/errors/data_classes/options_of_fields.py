"""Options of `field` that don't exist, and values that are only known while running."""

from dataclasses import dataclass, field

is_shown = len("a") == 1


@dataclass
class Point:
    x: int = field(default=1, shown=True)


@dataclass
class Other:
    y: int = field(default=1, repr=is_shown)
