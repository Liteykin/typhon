"""`namedtuple` inside of other code, with parts that Python refuses, or with defaults from elsewhere."""

from collections import namedtuple

for i in range(3):
    A = namedtuple("A", "a b")

size = 2
B = namedtuple("B", "a b", defaults=size)
C = namedtuple("C", "a b", defaults=(1, 2) * size)
D = namedtuple("D", "a b", defaults=(1,) * 2)
E = namedtuple("E", ("a", "b" "c"))
F = namedtuple("F", ["a", ""])
G = namedtuple("G", field_names=["a"], typename="G", defaults=None)
H = namedtuple("H")
I = namedtuple("I", "a", other=1)
print(D(), G(1))
