"""`del` for a value that nobody has computed."""

import sys
from functools import cached_property


class Report:
    def __init__(self, count: int) -> None:
        self.count = count

    @cached_property
    def double(self) -> int:
        return self.count * 2


report = Report(len(sys.argv))
print(report.double)
del report.double
print(report.__dict__)
if len(sys.argv) > 9:
    print(report.double)
del report.double
