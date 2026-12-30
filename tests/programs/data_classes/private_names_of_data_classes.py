"""Fields like `__x`, whose name gets the name of the class in front of it."""

from dataclasses import asdict, dataclass, field


@dataclass
class _Mix:
    __x: int = 1
    y_: int = 2


@dataclass
class More(_Mix):
    __z: int = field(default=3)
    hidden: int = field(default=3, repr=False)


print(_Mix(), More(), asdict(More()))
