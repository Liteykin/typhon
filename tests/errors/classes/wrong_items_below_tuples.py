"""Wrong values for classes below tuples, bytes, frozen sets and complex numbers."""


class P(tuple[int, int]):
    pass


class R(tuple[int, ...]):
    pass


class B(bytes):
    pass


class F(frozenset[str]):
    pass


class Z(complex):
    pass


class D(bytes):
    def __init__(self, text: str) -> None:
        self.text = text


a = P((1, "x"))
b = P((1, 2, 3))
c = P()
d = R(["a"])
e: tuple[str, str] = P((1, 2))
f = B("abc")
g = F([1])
h = Z("1", "2")
i = P((1, 2)) + 3
j: P = (1, 2)
k = D("text")
P((1, 2))[0] = 5
R([1]).append(3)
F(["a"]).add("b")
B(b"a")[0] = 3
x, y, z = P((1, 2))


def give(p: P) -> R:
    return p
