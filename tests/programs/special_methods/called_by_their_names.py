"""Special methods of numbers, texts and lists, called by their own names."""

number = 5
half = 2.5
items = [1, 2]

print(number.__pos__(), half.__pos__(), number.__neg__(), number.__abs__(), number.__invert__())
print(number.__rtruediv__(1), half.__rtruediv__(5.0), number.__rxor__(3), number.__rrshift__(100))
print(number.__rlshift__(1), number.__rsub__(1), number.__rand__(4), number.__rdivmod__(13))
print(number.__floordiv__(2), number.__divmod__(3), number.__mod__(3), number.__bool__(), number.__float__())
print(number.__lt__(6), half.__ge__(1.0), number.__ne__(5), number.__index__(), number.__hash__())
print(half.__trunc__(), half.__floor__(), half.__ceil__(), half.__round__(), half.__int__())
print(items.__imul__(2), items, items.__add__([3]), items.__len__())
print(b"ab".__contains__(97), b"ab".__lt__(b"ac"), b"ab".__eq__(b"ab"))
print("a%s".__mod__(5), "abc".__getitem__(1), "a".__str__(), "a".__repr__(), {1: 2}.__getitem__(1))
