"""A new list for each object of a data class."""
from dataclasses import dataclass, field


@dataclass(kw_only=True)
class Named:
    name: str
    tags: list[str] = field(default_factory=list)


print(Named(name="a"), Named(name="b", tags=["c"]))
