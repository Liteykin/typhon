from dataclasses import InitVar, dataclass, field


@dataclass
class Point:
    x: InitVar[list[int]] = field(default_factory=list)
