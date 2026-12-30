"""Loops over tuples that have `None` among their items."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n


class B(A):
    pass


for x in (1, None, 3):
    print(x)
for s in (None, "a"):
    print(s)
for a in (A(1), None, B(2)):
    if a is not None:
        print(a.n)
for y in (None, None):
    print(y)
print([q for q in ("x", None)])
