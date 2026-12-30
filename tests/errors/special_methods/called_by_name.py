"""Calls of special methods by name that Python answers with `NotImplemented`, or not at all."""

xs = [1, 2]
print((3).__add__("a"), (3).__add__(2.5), (3).__lt__("a"))
print((3).__add__(), xs.__contains__("a"), xs.__setitem__("a", 1))
print((1, 2).__rmul__(2), "a".__radd__("b"), xs.__nothing__(), {1}.__rand__({1}))
