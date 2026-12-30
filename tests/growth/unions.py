"""Many unions, and tests for what they are."""

total = 0


# Repeated:
class Left_0:
    size = 1


class Right_0:
    width = 2


def width_0(side: Left_0 | Right_0 | None) -> int:
    if side is None:
        return 0
    if isinstance(side, Left_0):
        return side.size
    return side.width


total += width_0(Left_0()) + width_0(Right_0()) + width_0(None)
# Once:
print(total)
