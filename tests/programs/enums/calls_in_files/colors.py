"""Enums that are made with a call."""

from enum import Enum as Base
from enum import IntFlag

Color = Base("Color", "RED GREEN")
Mode = IntFlag("Mode", ["READ", "WRITE"])


def other(color: Color) -> Color:
    return Color.GREEN if color is Color.RED else Color.RED
