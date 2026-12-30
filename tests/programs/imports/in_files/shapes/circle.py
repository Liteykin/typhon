from helpers import area
import helpers as h


class Circle:
    def __init__(self, r: float) -> None:
        self.r = r

    def area(self) -> float:
        return area(self.r)

    def __repr__(self) -> str:
        return f"Circle({self.r}, {h.LIMIT})"
