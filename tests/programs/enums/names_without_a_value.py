"""A name without a value in an enum is no member and no attribute."""

from enum import Enum, Flag, IntEnum, StrEnum


class Status(IntEnum):
    phrase: str
    code: int
    OK = 200
    LOST = 404

    @property
    def text(self) -> str:
        return self.name.lower()


class Kind(Enum):
    label: str
    A = 1
    B = "b"


class Rights(Flag):
    note: str
    R = 1
    W = 2


class Mode(StrEnum):
    about: "str | None"
    ON = "on"


class Only(Enum):
    x: int


print(list(Status), list(Kind), list(Rights), list(Mode), list(Only))
print(Status(200).text, len(Kind), Kind.__members__.keys())
print(hasattr(Status, "phrase"), hasattr(Status.OK, "phrase"))
