"""The exception that is being handled says something about an object that the loop changes. What is
told about it has to be what was true when the division failed.
"""


class Level:
    def __init__(self) -> None:
        self.height = 1.0


class Flood(Exception):
    def __init__(self, level: Level) -> None:
        super().__init__("flood")
        self.level = level

    def __str__(self) -> str:
        return f"at {self.level.height}"


def rise(level: Level, by: list[float]) -> None:
    for i in range(len(by)):
        level.height += 1.0 / by[i]


level = Level()
rise(level, [1.0, 2.0, 4.0])
print(level.height)
try:
    raise Flood(level)
except Flood:
    rise(level, [1.0, 0.0, 1.0, 1.0])
