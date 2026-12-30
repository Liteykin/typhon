"""What `vars`, `dir` and copies know about an attribute that was deleted."""

import copy


class A:
    def __init__(self, n: int) -> None:
        self.a = n
        self.b = "b"


x = A(1)
print(vars(x), x.__dict__, "a" in vars(x))
del x.a
print(vars(x), x.__dict__, "a" in vars(x), "a" in dir(x), len(vars(x)))
print([name for name in dir(x) if name[0] != "_"])


class Copied:
    def __init__(self, n: int) -> None:
        self.size = n
        self.items = [n]


first = Copied(1)
del first.size
second = copy.copy(first)
third = copy.deepcopy(first)
print(hasattr(second, "size"), hasattr(third, "size"), second.items is first.items, third.items is first.items)
first.size = 4
second = copy.copy(first)
print(second.size, third.items)
try:
    print(third.size)
except AttributeError as error:
    print(error)
