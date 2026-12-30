"""Members of a flag whose values are calculated."""

from enum import Flag


class Sides(Flag):
    TOP = 8
    LEFT = -8 & 15
    RIGHT = +4
    BOTTOM = 12 - 8
    BOTH = 3 * 2
    SMALL = 16 >> 2
    LARGE = 1 << 5


for side in [Sides.TOP, Sides.LEFT, Sides.RIGHT, Sides.BOTTOM, Sides.BOTH, Sides.SMALL, Sides.LARGE]:
    print(side, side.value)
