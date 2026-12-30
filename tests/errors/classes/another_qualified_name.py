"""Names that Python gives classes and files itself."""

import math


class Renamed:
    __qualname__ = "Other"


print(math.__spec__)
