"""The result of functions that return nothing, as an item, an argument and an attribute."""


def f(n: int) -> None:
    print("f", n)


def g(x: int | None) -> int | None:
    return f(1) if x is None else x


class C:
    def __init__(self) -> None:
        self.x: int | None = f(2)
        self.names: list[str | None] = [f(3), "a"]

    def go(self) -> None:
        self.x = f(4)


xs = [1]
print((f(5), 2)[1], (xs.append(2), xs)[1], [f(6), f(7)])
ys: list[int | None] = [f(8), 1]
x: int | None = f(9)
print(ys, x, g(None), g(3))
c = C()
c.go()
print(c.x, c.names)
ys.append(f(10))
ys[0] = f(11)
print(ys, f(12) or 5, 1 and f(13), f(14) is None, f(15) is not None)
d: dict[str, int | None] = {"a": f(16)}
print(d, f"{f(17)}", [f(i) for i in range(2)], [xs.append(i) for i in range(2)], xs)
h = lambda: (xs.append(5), "done")[1]
print(h(), (print("x"), 2)[1], g(f(18)), {"k": f(19)}, any(f(i) for i in range(2)))
print(list(map(f, [1, 2])), [i for i in [1, 2] if f(i) is None], str(f(20)))
print(list(map(f, [1, 2])), any(f(i) for i in range(2)), all(f(i) for i in range(2)), any([f(1), f(1)]))
print(list((f(i), i) for i in range(2)), list([f(i)] for i in range(2)), set(f(i) for i in range(2)))
zs: list[int | None] = list(map(f, [1, 2]))
zs.append(5)
print(zs, any(map(f, [1, 2])), any(not f(i) for i in [1, 2]))
