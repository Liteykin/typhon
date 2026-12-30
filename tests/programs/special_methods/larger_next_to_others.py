"""The larger of two objects, where others can be in the same place."""
from typing import Any


class Other:
    def __repr__(self) -> str:
        return "Other"


class Own:
    def __init__(self, x: float) -> None:
        self.x = x

    def __gt__(self, other: Own) -> bool:
        return self.x > other.x

    def __lt__(self, other: Own) -> bool:
        return self.x < other.x

    def __repr__(self) -> str:
        return f"Own({self.x})"


def look(x: Any) -> str:
    return f"{x}"


a, b = Own(1.0), Own(2.0)
print(look(Other()), look(a))
print(max(a, b), min(b, a), max([a, b]), min([b, a]), sorted([b, a]), a < b, max(b, a))
