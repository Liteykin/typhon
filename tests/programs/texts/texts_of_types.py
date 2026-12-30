"""The text of `type(x)`, also where the type depends on the run."""

import sys


class A:
    pass


def check(x: int | str | None, y: object) -> str:
    if not isinstance(x, str):
        msg = f"Expected string as input, found {type(x)}"
        return msg
    return "%s is %s" % (x, type(x)) + str(type(x))


one = len(sys.argv)
a = A()
print(type(a), f"{type(a)}", str(type(a)))
print(check(one, 1), check("a", 2), check(None, 3))
print(
    type(one),
    type(1.5),
    type("a"),
    type([one]),
    type({one: 2}),
    type({one}),
    type((one, 2)),
    type((one, "x")).__name__,
    type(b"a"),
)
print(f"{type(one)}|{type(one)!s}|{type(one > 2)}")
weights: list[int | float] = [1, 2.5]
for i in range(2):
    print(f"type {type(weights[i])} at index {i}")
try:
    raise TypeError(f"Unsupported type given for another ({type(weights)})")
except TypeError as error:
    print(error)
print("{} and {}".format(type(one), type("x")), type(one).__name__)
