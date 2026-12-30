"""`dict(x=1)` and `update(x=1)` with values and keys of other types."""

a = dict(x=1, y="b")
c: dict[int, int] = {1: 2}
c.update(a=1)
d = {"a": 1}
d.update(a="x")
d.update(a=1, a=2)
d.update([("a", 1)], b=2)
d.update(**{"a": 1})
e = dict([("a", 1)], b=2)
f = dict(1, 2)
