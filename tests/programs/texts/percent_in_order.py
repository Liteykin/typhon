"""`text % values` shows each value before the next one is computed."""

xs: list[int] = [0]


def more(n: int) -> int:
    xs.append(n)
    return n


print("%s %s" % (xs, more(1)))
print("%s %d" % (xs, more(2)))
print("%r %a" % (xs, more(3)))
print("%5s %-8.3s|" % (xs, more(4)))
print("{} {}".format(xs, more(5)))
print("%s" % xs, "%s and %s" % (more(6), xs))
print("%s %% %s" % (xs, more(7)))


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __str__(self) -> str:
        return f"str {self.n}"

    def __repr__(self) -> str:
        return f"repr {self.n}"

    def __format__(self, spec: str) -> str:
        return f"format {spec!r}"


a = A(1)
print("%s %r" % (a, a), "%s" % a, "%s" % (a,), f"{a} {a!s} {a!r}", "%10s|" % (a,), "{} {!s}".format(a, a))
print("%s and %s" % (None, True), "%s %s" % (1.5, 10**20), "%a" % ("é",), "%.2s" % ("héé",), "%s" % ("x",))
print("" % (), "%%" % (), "a%%b" % ())
