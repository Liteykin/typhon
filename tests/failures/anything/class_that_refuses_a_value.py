# The class in an `Any` raises the exception, and the line that calls it is in the traceback.
import sys
from typing import Any


class Even:
    def __init__(self, number: int) -> None:
        if number % 2:
            raise ValueError(f"{number} is odd")
        self.number = number


kinds: dict[str, Any] = {"even": Even, "int": int}
print(kinds["int"]("12"), kinds["even"](4).number)
try:
    kinds["int"]("four")
except ValueError as error:
    print(error)
kinds["even"](len(sys.argv))
