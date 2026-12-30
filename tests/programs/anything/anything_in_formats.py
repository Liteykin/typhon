"""`%`, `format` and f-strings with values that are an `Any`."""

from typing import Any

d: dict[tuple[int, int], Any] = {(1, 2): "x", (3, 4): [1]}
k: Any = (1, 2)
v: Any = {(1, 2): 5}
print(d[(3, 4)], v[(1, 2)], (1, 2) in v, (2, 2) in v)
t: Any = (1, "a")
print("%s and %s" % t)
print("%s" % (t,))
n: Any = 7
print("%d %05.1f" % (n, n), "%s" % n, "%x" % n)
fmt = "%s-%d"
print(fmt % ("a", n))
one: Any = 3.7
print("%d" % one)
try:
    print("%d" % t)
except TypeError as e:
    print(e)
try:
    s: list[Any] = ["abc"]
    print("%d" % s[0])
except TypeError as e:
    print(e)


def fill(fmt: str, x: Any) -> None:
    try:
        print(fmt % x, "%s!" % x, "<%5s|%-5s>" % (x, x))
    except TypeError as e:
        print(type(e).__name__, e)


xs: list[Any] = [1, "a", 2.5, None, (1,), (1, 2), [1, 2], {"a": 1}, True]
for x in xs:
    fill("%s", x)
    fill("%d", x)
    fill("%s %s", x)
    fill("%%", x)
pair = ("a", 5)
print(fmt % pair)
print("%(a)s and %(b)d" % {"a": 1, "b": 2})
info: Any = {"a": 1, "b": 2}
print("%(a)s and %(b)d" % info)
row: dict[str, Any] = {"a": 1, "b": 2.75}
print("%(a)s and %(b)d" % row)
for x in xs:
    try:
        print("%s %d" % (x, x))
    except TypeError as e:
        print(e)
    try:
        print("%(k)s %(k)5s" % {"k": x})
    except TypeError as e:
        print(e)
