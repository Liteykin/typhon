"""Many enums, and tests for their members."""

from enum import Enum

total = 0


# Repeated:
class Color_0(Enum):
    RED = 0
    GREEN = 1


def is_red_0(color: Color_0) -> bool:
    match color:
        case Color_0.RED:
            return True
        case Color_0.GREEN:
            return False


total += is_red_0(Color_0.RED)
# Once:
print(total)
