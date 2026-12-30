"""`del` of attributes, and what reading them does afterwards."""

import sys

n = len(sys.argv)


class A:
    def __init__(self, v: int) -> None:
        self.n = v
        self.s = "x" * v


class B(A):
    def __init__(self, v: int) -> None:
        super().__init__(v)
        self.k = [v]


def show(a: A) -> None:
    try:
        print(a.n)
    except AttributeError as e:
        print("no", e)
    try:
        print(a.s)
    except AttributeError as e:
        print("no", e)


a = A(n)
b = B(n + 1)
show(a); show(b)
del a.n
del b.s
show(a); show(b)
try:
    del a.n
except AttributeError as e:
    print(e)
a.n = 10 ** 30
b.s = "back"
show(a); show(b)
a.n += 1
del b.n
try:
    b.n += 1
except AttributeError as e:
    print(e)
show(a); show(b)
