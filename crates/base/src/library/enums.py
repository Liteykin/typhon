# What `Enum` and the others are as types. A program only gets this if it asks for one of them.

from enum import Enum, Flag, IntEnum, IntFlag, StrEnum

class _Enum(Enum):
    pass

class _IntEnum(_Enum, IntEnum):
    pass

class _StrEnum(_Enum, StrEnum):
    pass

class _Flag(_Enum, Flag):
    pass

class _IntFlag(_Flag, IntFlag):
    pass
