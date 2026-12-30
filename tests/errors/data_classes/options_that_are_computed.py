"""Options of a field have to be written out."""

from dataclasses import dataclass, field

shown = True


@dataclass
class Entry:
    name: str = field(default="a", repr=shown)
