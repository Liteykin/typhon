"""Copies of objects with a class below `UserDict` or `UserList`."""

import copy
from collections import UserDict, UserList


class A(UserDict[str, int]):
    pass


class B(UserList[int]):
    pass


a, b = A(x=1), B([1, 2])
c = copy.copy(a)
d = a.copy()
e = a | a
f = b + b
g = b * 2
print(copy.copy(UserDict(x=1)), copy.deepcopy(a))
