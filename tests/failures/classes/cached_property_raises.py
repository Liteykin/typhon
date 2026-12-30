"""An exception while a value is computed that would be kept."""

import sys
from functools import cached_property


class Report:
    def __init__(self, lines: list[str]) -> None:
        self.lines = lines

    @cached_property
    def longest(self) -> int:
        return max(len(line) for line in self.lines)


report = Report(sys.argv[1:])
try:
    print(report.longest)
except ValueError:
    print("empty")
print(report.longest)
