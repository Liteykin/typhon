"""One small program for every built-in function and type of Python, by its name."""

# === Ellipsis
print(... is Ellipsis)

# === False
print(False)

# === None
print(None)

# === NotImplemented
class A:
    def __eq__(self, other: object) -> bool:
        return NotImplemented


print(A() == 1)

# === True
print(True)

# === abs
print(abs(-3), abs(-2.5))

# === aiter
import asyncio
from collections.abc import AsyncIterator


async def items() -> AsyncIterator[int]:
    yield 1


async def main() -> None:
    async for item in aiter(items()):
        print(item)


asyncio.run(main())

# === all
print(all([1, 0]), all(n > 0 for n in [1, 2]))

# === anext
import asyncio
from collections.abc import AsyncIterator


async def items() -> AsyncIterator[int]:
    yield 1


async def main() -> None:
    print(await anext(items()))


asyncio.run(main())

# === any
print(any([1, 0]), any(n > 5 for n in [1, 2]))

# === ascii
print(ascii("é"))

# === bin
print(bin(10))

# === bool
print(bool([]), bool("a"))

# === breakpoint
import os

os.environ["PYTHONBREAKPOINT"] = "0"
breakpoint()
print("on")

# === bytearray
b = bytearray(b"ab")
b[0] = 99
print(b)

# === bytes
print(bytes([97, 98]), bytes(2))

# === callable
def f() -> None:
    pass


print(callable(f), callable(1))

# === chr
print(chr(97))

# === classmethod
class A:
    @classmethod
    def f(cls) -> str:
        return cls.__name__


print(A.f())

# === compile
print(eval(compile("1 + 1", "text", "eval")))

# === complex
print(complex(1, 2) * 2)

# === delattr
class A:
    def __init__(self) -> None:
        self.n = 1


a = A()
delattr(a, "n")
print(hasattr(a, "n"))

# === dict
print(dict(a=1), dict([("b", 2)]))

# === dir
class A:
    n = 1


print("n" in dir(A))

# === divmod
print(divmod(7, 2), divmod(-7.5, 2))

# === enumerate
print(list(enumerate(["a", "b"], start=1)))

# === eval
print(eval("1 + 1"))

# === exec
exec("print(1)")

# === filter
print(list(filter(None, [0, 1, 2])))

# === float
print(float("1.5"), float(2), float("inf"))

# === format
print(format(3.14159, ".2f"), format(255, "x"))

# === frozendict
print(frozendict(a=1)["a"])

# === frozenset
print(frozenset([1]))

# === getattr
class A:
    def __init__(self) -> None:
        self.n = 1


print(getattr(A(), "n"), getattr(A(), "m", 2))

# === globals
n = 1
print(globals()["n"])

# === hasattr
class A:
    def __init__(self) -> None:
        self.n = 1


print(hasattr(A(), "n"), hasattr(A(), "m"))

# === hash
print(hash(5), hash((1, 2)) == hash((1, 2)))

# === hex
print(hex(255))

# === id
a = [1]
b = a
print(id(a) == id(b))

# === input
print(input("> "))

# === int
print(int("12"), int("ff", 16), int(3.9))

# === isinstance
x: int | str = 1
print(isinstance(x, int), isinstance(x, (str, float)))

# === issubclass
class A:
    pass


class B(A):
    pass


print(issubclass(B, A), issubclass(A, B))

# === iter
it = iter([1, 2])
print(next(it), next(it))

# === len
print(len([1, 2]), len("abc"))

# === list
print(list("ab"), list(range(3)))

# === locals
def f() -> int:
    n = 1
    return locals()["n"]


print(f())

# === map
print(list(map(str, [1, 2])))

# === max
print(max([1, 3, 2]), max("a", "bb", key=len), max([], default=0))

# === memoryview
print(memoryview(b"abc")[1])

# === min
print(min([1, 3, 2]), min(4, 5))

# === next
it = iter([1])
print(next(it), next(it, 0))

# === object
a = object()
print(a is a)

# === oct
print(oct(8))

# === open
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.txt")
    with open(path, "w") as file:
        file.write("text")
    with open(path) as file:
        print(file.read())

# === ord
print(ord("a"))

# === pow
print(pow(2, 5), pow(2, 5, 7))

# === print
print("a", 1, sep="-", end="!\n")

# === property
class A:
    @property
    def n(self) -> int:
        return 1


print(A().n)

# === range
print(list(range(5, 0, -2)), 3 in range(4))

# === repr
print(repr("a\n"))

# === reversed
print(list(reversed([1, 2, 3])))

# === round
print(round(2.5), round(3.14159, 2))

# === sentinel
Missing = sentinel("Missing")
print(Missing)

# === set
print(set([1, 1]))

# === setattr
class A:
    def __init__(self) -> None:
        self.n = 1


a = A()
setattr(a, "n", 2)
print(a.n)

# === slice
print([1, 2, 3][slice(1, None)])

# === sorted
print(sorted([3, 1, 2], reverse=True), sorted(["bb", "a"], key=len))

# === staticmethod
class A:
    @staticmethod
    def f(n: int) -> int:
        return n


print(A.f(1))

# === str
print(str(1.5), str(b"a", "utf-8"))

# === sum
print(sum([1, 2]), sum([0.1] * 10))

# === super
class A:
    def f(self) -> int:
        return 1


class B(A):
    def f(self) -> int:
        return super().f() + 1


print(B().f())

# === tuple
print(tuple([1, 2]))

# === type
print(type(1).__name__, type("a") is str)

# === vars
class A:
    def __init__(self) -> None:
        self.n = 1


print(vars(A()))

# === zip
print(list(zip([1, 2], "ab")))
