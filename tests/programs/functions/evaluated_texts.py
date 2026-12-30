"""Texts with code that is known before the program runs."""

x = 3
exec("y = x + 1\nprint(y)")
print(y)


def f(a: int) -> int:
    b = 5
    exec("b = a * 2\nprint(b)")
    exec("b += 1; print(b)")
    print(b)
    return eval("a + b")


print(f(4))
c = compile("x * 7", "<text>", "eval")
print(eval(c), c.co_filename)
print(eval("  x + 1"), eval("a + 1", {"a": 4}), eval("a + b", {"a": 4}, {"b": 2}))
print(eval("(1,\n 2)"))
print(eval("[n * x for n in (1, 2)]"), eval("'a' + \"b\"").upper())
exec("""
def double(n: int) -> int:
    return n * 2


class Point:
    def __init__(self, x: int) -> None:
        self.x = x


for n in range(3):
    print(double(n), Point(n).x)
""")
print(double(21), Point(3).x)
exec("a = 1; b = 2\nprint(a + b)", {})


def g(xs: list[int]) -> None:
    k = 2
    exec("n = 3\nprint([x * n * k for x in xs])\nprint(n)")
    exec("total = x", globals())


total = 0
g([1, 2])
print(total)
