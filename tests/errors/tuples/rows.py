"""Changes and wrong items of a `tuple[int, ...]`."""


def f(*xs: int) -> list[int]:
    xs[0] = 1
    xs.append(3)
    xs.sort()
    return xs


a: tuple[int, ...] = (1, "x")
b: tuple[int, ...] = [1, 2]
c: tuple[int, ...] = (1, 2)
c[0] = 5
del c[0]
c[1:] = (3,)
c.append(4)
c.foo()
print(c.index("x"), c == [1, 2], c < [1], c + [3], c + ("x",))
c += [3]
c += 3
c *= 2
d = (1, *["a", "b"])
e: tuple[int, int] = c
g: list[int] = c
print(*c[0])
for i, j in c:
    print(i)
h = {c: 1, ([1],): 2}
k: dict[tuple[list[int], ...], int] = {}
c.copy()


print(isinstance(c, tuple), tuple(c, c))
v: tuple = (1, 2)
print(f(1).foo)
