"""`lazy` for files of the program, at places where it doesn't work, and imports inside of a class."""

lazy import json
lazy from math import missing
lazy from math import *


def f() -> None:
    lazy import math


class A:
    import math


print(json.dumps(1))
