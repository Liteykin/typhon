"""An error in the code of a text shows that text in the traceback."""

import sys


def check(text: int) -> None:
    exec("low = text - 1\nprint(low // text)")


try:
    check(len(sys.argv) - 1)
except ZeroDivisionError as error:
    print(error)
exec("import math\nprint(math.floor(2.5))")
print(math.ceil(2.5))
words = ["a", "b"]
for word in words:
    exec("print(word * 2)")
if eval("len(words) > 1"):
    print("more")


class Tree:
    def eval(self, text: str) -> str:
        return "own " + text

    def compile(self) -> int:
        return 1

    def exec(self, n: int) -> int:
        return n


print(Tree().eval("1 + 1"), Tree().compile(), Tree().exec(3))
check(0 if len(words) > 5 else 1)
exec("def broken() -> int:\n    return 1 // (len(words) - 2)\n\nbroken()")
