"""`place op= value`, where the value takes something out of the same list or dictionary."""


class C:
    def __init__(self) -> None:
        self.xs = [1, 2, 3]
        self.n = 1


c = C()
xs = [1, 2, 3]
xs[0] += xs.pop()
print(xs)
xs += [xs.pop(), 7]
print(xs)
c.xs[1] *= c.xs.pop()
print(c.xs)
c.xs += [c.xs.pop()]
c.n += c.xs.pop() + len(c.xs)
print(c.xs, c.n)
d = {"a": 1, "b": 2}
d["a"] += d.pop("a")
print(d)
d["b"] += d.pop("b") + len(d)
print(d)
try:
    xs[len(xs) - 1] += xs.pop()
except IndexError as e:
    print(e, xs)
