"""What `del` can take away."""

import os
from dataclasses import dataclass


@dataclass
class A:
    n: int


def f() -> None:
    pass


total = 3


def g() -> None:
    global total
    del total


a = A(1)
del f
del os
del A
