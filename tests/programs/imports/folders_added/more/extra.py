"""Only one function needs this."""

import os
import struct
import sys

sys.path.append(os.path.dirname(__file__))


def text() -> str:
    return "extra" + struct.pack("2B", 97, 98).decode()
