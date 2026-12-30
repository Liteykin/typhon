"""`issubclass` for classes that are only known while the program runs."""

import sys
class A(Warning):
    pass
class B(A):
    pass
class Plain:
    pass
class Low(Plain):
    pass
def sub(c: type[Warning], d: type[Warning]) -> bool:
    return issubclass(c, d)
def low(c: type[Plain]) -> bool:
    return issubclass(c, Low)
def some(c: type[Exception]) -> bool:
    return issubclass(c, (A, OSError))
def anything(c: type) -> bool:
    return issubclass(c, Exception)
print(sub(A, Warning), sub(B, A), sub(A, B), sub(UserWarning, B), sub(UserWarning, UserWarning))
print(low(Plain), low(Low), some(B), some(FileNotFoundError), some(ValueError), some(Warning))
w: Warning = B("x")
print(issubclass(type(w), A), issubclass(type(w), UserWarning), issubclass(type(w), Plain))
print(anything(A), anything(Plain), anything(ValueError))
kinds: list[type[Warning]] = [A, B, UserWarning]
print([k.__name__ for k in kinds if issubclass(k, A)], issubclass(kinds[len(sys.argv)], kinds[0]))
print(issubclass(B, kinds[0]), issubclass(A, kinds[1]))
