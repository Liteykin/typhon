"""A field without a default after one that has one."""

from dataclasses import dataclass


@dataclass
class Late:
    size: int = 5
    name: str
