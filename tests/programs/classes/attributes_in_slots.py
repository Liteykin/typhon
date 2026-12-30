"""Attributes of classes with `__slots__`, which start without a value."""


class S:
    __slots__ = ["n", "m", "unused"]

    def __init__(self, n: int) -> None:
        self.n = n


class T(S):
    __slots__ = ("k",)


s = S(1)
try:
    print(s.m)
except AttributeError as error:
    print(error)
s.m = 5
print(s.m, hasattr(s, "m"), getattr(s, "unused", None))
del s.m
try:
    del s.m
except AttributeError as error:
    print("again", error)
try:
    delattr(s, "m")
except AttributeError as error:
    print("again", error)
t = T(2)
t.m = 7
t.k = "k"
print(t.m, t.k, t.n)
for name in ["k", "n", "k", "z", "unused"]:
    try:
        delattr(t, name)
        print(hasattr(t, name))
    except AttributeError as error:
        print("cannot", error)
t.n = 1
t.n += 1
print(t.n)
