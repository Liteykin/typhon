from dataclasses import dataclass


@dataclass
class Square:
    side: float

    def area(self) -> float:
        return self.side**2
