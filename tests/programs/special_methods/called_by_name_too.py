"""More special methods by name: both sides of operators, and the names that such types have."""

import sys

n = len(sys.argv)
print((3).__sub__(n), (3).__rsub__(n), (3.0).__truediv__(2), (7).__rfloordiv__(20), (2).__rpow__(3), "a%s".__mod__("b"))
print((1).__and__(3), (1).__ror__(4), (1).__lshift__(3), (3).__rlshift__(1), True.__xor__(False), True.__int__(), (0).__bool__())
xs = [1, 2, 3]
xs.append(n)
total = 0
for i in range(xs.__len__()):
    total = total.__add__(xs.__getitem__(i))
print(total, xs.__reversed__().__next__(), "abc".__getitem__(1), "abc".__getitem__(slice(0, 2)), xs[0].__eq__(1))
items = {1, 2}
print(items.__and__({2}), items.__contains__(5), items.__len__(), items.__isub__({1}), items.__ixor__({7}), items.__iand__({7, 8}))
print((1, 2).__contains__(2), (1, 2).__getitem__(0), (1, 2).__add__((3,)), {"a": 1}.__or__({"b": 2}), {"a": 1}.__iter__().__next__())
print((5).__rdivmod__(17), (2.5).__divmod__(1.0), (2.5).__hash__() == hash(2.5), "é".__repr__(), (3).__format__("05d"))

fs = frozenset([1, 2])
r = range(5)
print(fs.__len__(), r.__len__(), r.__contains__(3), fs.__contains__(1), r.__getitem__(2), r.__eq__(range(5)))
print((1 + 2j).__add__(1), (1 + 2j).__complex__())
b = bytearray(b"abc")
b.__setitem__(0, 65)
print(b, b.__len__(), b"ab".__contains__(97), b"a".__add__(b"b"), b"%d".__mod__(3))
b.__delitem__(1)
print(b.__iadd__(b"x"), b.__imul__(2), b)
print(hasattr(3, "__len__"), hasattr([1], "__iter__"), hasattr({}, "keys"), hasattr([], "keys"), hasattr(set(), "add"))
print(hasattr(fs, "__iter__"), hasattr(r, "start"), hasattr(1j, "__abs__"), getattr([], "nothing", 3))
print(len(dir(fs)), len(dir(b)), len(dir(1j)), len(dir(r)), dir(memoryview(b"a"))[-3:])
