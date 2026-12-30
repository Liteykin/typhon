"""Programs that give an exception other `args`."""

import sys


class Bad(ValueError):
    def __init__(self, code: int) -> None:
        super().__init__(code)
        self.code = code


for error in [ValueError(1), Bad(2)]:
    error.args = ("x", len(sys.argv))
    print(error, repr(error), error.args)
    error.args += (3,)
    print(error, len(error.args))
    error.args = ()
    print([str(error)], repr(error))

try:
    int("x" * len(sys.argv))
except ValueError as wrong:
    wrong.args = (wrong.args[0] + "!",)
    print(wrong, repr(wrong))
