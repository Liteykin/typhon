"""`%` and `str.format` with all kinds of values, and the order in which they are computed."""


class P:
    def __init__(self, x: int) -> None:
        self.x = x
        self.tags = ["a", "b"]

    def __repr__(self) -> str:
        return f"P({self.x})"


def note(n: int) -> int:
    print("note", n)
    return n


def pair() -> tuple[str, int]:
    print("pair")
    return "k", 7


p = P(3)
name = "Ann"
print("a %d" % 3)
print("%s is %5.1f%% of %-6s|" % (name, 12.345, "abc"))
print("%d %d" % (note(1), note(2)))
print("%s=%d" % pair())
print("%r %a" % (name, "é"))
print("%s %s" % (p, [p, p]))
print("%05d|%+d|% d|%-5d|%x|%#x|%X|%o" % (42, 42, 42, 42, 255, 255, 255, 8))
print("%d %d %5d" % (3.99, -3.99, True))
print("%e %E %g %G %f" % (1.5, 1.5, 1e20, 1e-10, 2))
print("%(a)s and %(b)d, %(a)s" % {"a": "x", "b": 5})
d = {"one": 1, "two": 2}
print("%(one)d + %(two)03d" % d)
print("100%%" % ())
print("%s" % None, "%s" % (None,))
print("{} {}".format(1, "b"))
print("{1} {0} {1!r}".format("x", "y"))
print("{:>5}|{:<5}|{:^5}|{:05.1f}".format("a", "b", "c", 2.25))
print("{name} is {age:03d}".format(name=name, age=7))
print("{0.x} {0.tags[1]} {1[one]} {{}}".format(p, d))
print("{:{}}|{:{w}.{p}f}".format("a", 4, 3.14159, w=8, p=2))
print("{} {}".format(note(3), note(4)), "x")
print("no values".format())
print("unused".format(note(9)))
xs = [1]


def grow() -> int:
    xs.append(2)
    return len(xs)


print("%s %d" % (xs, grow()))
print("{} {}".format(xs, grow()))
text = "%s;" % name * 2
print(text)
