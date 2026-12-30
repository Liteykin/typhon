"""`join` puts the values of the members of a `StrEnum` together."""

from enum import StrEnum, auto


class Status(StrEnum):
    ON = "on"
    OFF = auto()
    ELSE = "something else, which is longer"


def found(which: list[Status]) -> str:
    return ", ".join(which)


print(found([Status.ON, Status.OFF]), found([]), found([Status.ELSE] * 3))
print("|".join(Status))
print("-".join(s for s in Status if s != "on"))
print("".join((Status.ON, Status.OFF)), "/".join({Status.OFF: 1, Status.ON: 2}), "+".join({Status.ON}))
print(" ".join(sorted(Status, key=len)), " ".join(s.upper() for s in Status), " ".join(map(str, Status)))
print(Status.OFF.join("abc"), Status.OFF.join(Status), "".join(reversed(list(Status))))
