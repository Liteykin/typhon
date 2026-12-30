"""What `args` of a group has, and setting it."""


class Batch(ExceptionGroup[Exception]):
    pass


print(Batch("a", [ValueError(1)]).args)
e = ExceptionGroup("b", (KeyError("k"), ValueError(2)))
print(e.args)
try:
    e.args = ("x", 1)
    raise e
except ExceptionGroup as g:
    print(g.args, str(g), repr(g))


def f(*args: int) -> int:
    return sum(args)


print(f(1, 2))
