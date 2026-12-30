"""Module variables that not every path sets, read at the top and in functions."""

import sys

if len(sys.argv) > 5:
    result = "many"
elif len(sys.argv) > 0:
    result = "few"
print(result)
for word in sys.argv[9:]:
    size = len(word)
try:
    print(size)
except NameError as error:
    print(type(error).__name__, error)


def show() -> None:
    print(result)
    try:
        print(size + 1)
    except NameError as error:
        print(type(error).__name__, error)


show()
size = 3
show()
