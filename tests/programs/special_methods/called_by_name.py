"""Special methods of built-in types, called by their names."""

import sys

n = len(sys.argv)
xs: list[int] = [3, n]
d: dict[str, int] = {"a": n}
print(xs.__len__(), (3).__add__(n), "a".__len__(), "abc".__contains__("b"), xs.__getitem__(1), n.__abs__(), n.__int__(), (2.5).__int__())
print(n.__index__(), n.__float__(), n.__str__(), xs.__iter__().__next__(), n.__lt__(3), "a".__lt__("b"), n.__eq__(1), n.__hash__())
u: int | str = "abc" if n > 5 else 3
print(u.__str__(), u.__repr__(), u.__hash__() == hash(u))
xs.__setitem__(0, 7)
d.__setitem__("b", 5)
d.__delitem__("a")
print(xs, d, d.__contains__("a"), d.__getitem__("b"), [d.__setitem__("c", 1), d])
print((2.5).__floor__(), (-2.5).__floor__(), (2.5).__ceil__(), (-2.5).__trunc__(), (5).__divmod__(3), (2.567).__round__(1), (5).__format__(">4"))
print(xs.__iadd__([1]), xs, xs.__add__([2]), xs.__mul__(2), xs.__rmul__(2), {1}.__or__({2}), {1}.__sub__({2}), {1}.__ior__({3}))
print((1 + 2j).__abs__(), (3).__neg__(), (3).__invert__(), (3).__radd__(4), (7).__pow__(2), (7).__and__(3), b"ab".__len__(), b"ab".__getitem__(0))
print(sorted(d, key=d.__getitem__), list(map(xs.__getitem__, [0, 1])), list(map(xs.__contains__, [7, 8])))
print(str.__len__("ab"), int.__add__(3, 4), list.__len__(xs), (1, 2).__len__(), (1, 2).__eq__((1, 2)), {1: 2}.__len__())
words = {"b", "a"}
print(list(filter(words.__contains__, ["a", "c"])), "x".join(map(str.__str__, ["a", "b"])))
try:
    print(xs.__getitem__(n + 20))
except IndexError as error:
    print(error)
try:
    print(d.__getitem__("zz"))
except KeyError as error:
    print(error)
