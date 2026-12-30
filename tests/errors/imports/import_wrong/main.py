"""Wrong uses of a function and a class of another file, which are shown, too."""

import helpers


def f() -> int:
    return helpers.area("x") + helpers.Shape().size


print(f())
