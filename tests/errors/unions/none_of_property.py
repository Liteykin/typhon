"""`isinstance(thing.owner, NoneType)`, where a property would run twice."""

from types import NoneType


class Thing:
    @property
    def owner(self) -> str | None:
        print("asked")
        return None


def name() -> str | None:
    return None


thing = Thing()
print(isinstance(thing.owner, (str, NoneType)))
