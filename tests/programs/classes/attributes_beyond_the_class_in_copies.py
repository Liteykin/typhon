"""A deep copy also has the attributes that the class does not mention."""

import copy
import sys


class A:
    def __init__(self, **values: list[int]) -> None:
        for name, value in values.items():
            setattr(self, name, value)


a = A(x=[1, 2], y=[len(sys.argv)])
b = copy.deepcopy(a)
b.x.append(3)
setattr(b, "z" * len(sys.argv), [5])
print(vars(a), vars(b))
