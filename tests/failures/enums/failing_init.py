"""An `__init__` of an enum that raises an exception."""

import sys
from enum import Enum


class Port(Enum):
    HTTP = 80, "web"
    BAD = 70000, "none"

    def __init__(self, number: int, text: str) -> None:
        if number > 65535 * len(sys.argv):
            raise ValueError(f"bad port {number}")
        self.number = number
        self.text = text


print(Port.HTTP.number)
