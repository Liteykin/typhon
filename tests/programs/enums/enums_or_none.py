"""A member or `None` in `match`, in comparisons and in lists."""

from enum import IntEnum, StrEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Status(StrEnum):
    ON = "on"
    OFF = "off"


def f(a: Level | None, s: Status | None) -> int:
    match a:
        case Level.LOW:
            return 1
        case 2:
            return 7
        case None:
            return 2
        case _:
            return 3


def h(s: Status | None) -> int:
    match s:
        case "on":
            return 1
        case Status.OFF:
            return 7
        case _:
            return 3


def g(a: Level | None) -> bool:
    return a == Level.LOW or a == 2 or 2 == a


def k(a: Level | None, s: Status | None) -> bool:
    if a is None or s is None:
        return False
    return a == 1 and s == "on"


for a in (Level.LOW, Level.HIGH, None):
    for s in (Status.ON, Status.OFF, None):
        print(f(a, s), g(a), h(s), k(a, s))
levels: list[Level | None] = [Level.LOW, None, Level.HIGH]
states: list[Status | None] = [Status.ON, None, Status.OFF]
print([a in (Level.LOW, Level.HIGH) for a in levels], [a in (1, 5) for a in levels], [s in ("on", "x") for s in states])
print([s in {Status.OFF} for s in states], [a not in [1, 2] for a in levels], [a != b for a in levels for b in levels])
print([x == y for x in ["on", None] for y in states], Level.LOW in levels, 1 != levels[1], None in levels)


def j(c: bool, d: bool) -> None:
    print(
        (Status.ON if c else None) == "on", (Status.ON if c else Status.OFF) + "!", (Status.ON if d else None) != "on"
    )


j(True, False)
j(False, True)
