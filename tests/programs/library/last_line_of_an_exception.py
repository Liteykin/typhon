"""`traceback.format_exception_only` asks an exception that nobody raised for its text."""

import traceback


class Counted(Exception):
    def __init__(self, count: int) -> None:
        self.count = count

    def __str__(self) -> str:
        return f"counted to {self.count}"


print(traceback.format_exception_only(Counted(3)))
print(traceback.format_exception_only(ValueError("a", 1)))
