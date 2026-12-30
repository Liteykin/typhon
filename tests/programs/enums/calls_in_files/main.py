"""Enums that another file makes with a call."""

import sys

import colors
from colors import Color, Mode, other


def name_of(mode: Mode) -> str | None:
    return (mode | Mode.READ).name


color = Color(len(sys.argv))
print(other(color), colors.Color.RED, [c.value for c in Color], name_of(Mode.WRITE), name_of(Mode.READ))
