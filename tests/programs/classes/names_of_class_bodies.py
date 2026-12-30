"""The lines of a class body use what the lines above them set."""

import sys
from dataclasses import dataclass, field


class Config:
    WIDTH = 4
    HEIGHT: int = WIDTH + 1
    AREA = WIDTH * HEIGHT
    NAMES = ["a", "bb", "ccc"]
    LONGEST = max(NAMES, key=len)
    SIZES = [len(name) for name in NAMES]
    TABLE = {name: len(name) for name in NAMES}
    LAST = NAMES[-1]
    TITLE = f"{WIDTH}x{HEIGHT}"
    STEPS = (1, 2, 3)
    TOTAL = sum(STEPS)

    def area(self, scale: int = AREA, names: list[str] = NAMES) -> int:
        return scale * len(names)


@dataclass
class Item:
    a: int = 3
    b: int = a
    c: float = -1.5
    d: float = c
    e: list[int] = field(default_factory=list)
    f: str = "x"
    g: str = f + "y"


WIDTH = 100


class Uses:
    WIDTH = WIDTH + 1
    DOUBLE = WIDTH * 2


def main() -> None:
    n = len(sys.argv)
    c = Config()
    print(Config.HEIGHT, Config.AREA, Config.LONGEST, Config.SIZES, Config.TABLE, Config.LAST, Config.TITLE)
    print(Config.TOTAL, c.area(), c.area(n), c.WIDTH)
    print(Item(), Item(5), Item(n, c=2.0))
    print(WIDTH, Uses.WIDTH, Uses.DOUBLE)


main()
