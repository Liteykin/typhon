"""Objects with `__index__` or `__float__` where Python wants a number."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __index__(self) -> int:
        return self.n


xs = [5, 6, 7]
a = A(1)
print(xs[a])
xs[a] = 3
print(xs[a:])
print("abc"[a], (1, 2, 3)[a:3], b"abc"[a])
del xs[a]
print(range(a), hex(a), bin(a), oct(a), int(a), chr(a), float(a), complex(a))
print("x" * a, xs * a, "abc".split("b", a), round(1.23, a), xs.pop(a))


import math
import operator
import random
from collections import deque
from itertools import islice


class B(A):
    def __index__(self) -> int:
        print("asked")
        return super().__index__() * 2


class F:
    def __init__(self, x: float) -> None:
        self.x = x

    def __float__(self) -> float:
        return self.x


ys = list(range(10))
for b in (A(2), B(3), A(-1)):
    print(ys[b], ys[:b], ys[b:b], "hello"[b:], operator.index(b), "%d %x %.2f" % (b, b, b))
    print(math.gcd(b, 4), math.factorial(abs(operator.index(b))), 3 in ys[: operator.index(b)])
    ys[b] = 100
    print(ys)
ys.insert(A(0), 7)
print(ys, ys.index(7, A(0)), list(islice(ys, A(3))), list(enumerate("ab", A(5))))
print(math.sqrt(F(2.0)), math.sqrt(A(9)), float(F(0.5)), math.hypot(F(3.0), F(4.0)), math.pow(A(2), F(3.0)))
print(divmod(7, operator.index(A(3))), bytes(A(3)), bytearray(A(2)), (5).to_bytes(A(2), "big"))
d = deque([1, 2, 3])
d.rotate(A(1))
print(d, operator.index(True), operator.index(7), operator.length_hint([1, 2]), operator.length_hint("abc", 9))
print(operator.length_hint(A(1), 4), operator.length_hint(A(1)), random.Random(1).randrange(A(5), A(9)))
print(list(map(operator.index, [A(1), B(2)])), int("11", A(2)), [0] * A(3), A(2) * "ab", (1,) * A(2))
try:
    print(ys[A(100)])
except IndexError as e:
    print(e)
