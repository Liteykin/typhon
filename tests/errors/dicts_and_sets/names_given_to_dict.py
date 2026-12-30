"""Calls of `dict` with the same name twice, and with `**` between other arguments."""

more = {"a": 1}
print(dict(a=1, a=2))
print(dict(b=2, **more))
print(dict(**more, b=2))
