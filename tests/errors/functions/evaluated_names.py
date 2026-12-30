"""Names that the code in a text doesn't know, and texts that nobody knows."""

import sys


def f(n: int) -> None:
    exec("print(n)", globals())
    exec("k = 1\nprint((lambda: k)())")
    print(eval("n.upper()"), eval("nn"), eval("n + m", {"m": 1}))


f(1)
eval(sys.argv[1])
print(exec("1"))
print(eval("1 + \"a\""))
print(dir())
