"""One small program for every node of Python's own syntax tree, by the name of the node."""

# === FunctionDef
def f(n: int) -> int:
    return n


print(f(1))

# === AsyncFunctionDef
import asyncio


async def f() -> int:
    return 1


print(asyncio.run(f()))

# === ClassDef
class A:
    def f(self) -> int:
        return 1


print(A().f())

# === Return
def f() -> int:
    return 1


print(f())

# === Delete
xs = [1, 2]
del xs[0]
n = 3
del n
print(xs)

# === Assign
a = b = 1
print(a, b)

# === TypeAlias
type Row = list[int]
row: Row = [1]
print(row)

# === AugAssign
n = 1
n += 2
print(n)

# === AnnAssign
n: int = 1
print(n)

# === For
for i in range(3):
    print(i)
else:
    print("end")

# === AsyncFor
import asyncio
from collections.abc import AsyncIterator


async def items() -> AsyncIterator[int]:
    yield 1


async def main() -> None:
    async for item in items():
        print(item)


asyncio.run(main())

# === While
n = 3
while n:
    n -= 1
print(n)

# === If
n = 1
if n > 1:
    print("more")
elif n == 1:
    print("one")
else:
    print("less")

# === With
class A:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, *args: object) -> None:
        print("end")


with A() as n:
    print(n)

# === AsyncWith
import asyncio


async def main() -> None:
    async with asyncio.Lock():
        print("in")


asyncio.run(main())

# === Match
n = 1
match n:
    case 1:
        print("one")
    case _:
        print("other")

# === Raise
try:
    raise ValueError("no") from None
except ValueError as error:
    print(error)

# === Try
try:
    print(1 // 0)
except ZeroDivisionError:
    print("zero")
else:
    print("fine")
finally:
    print("end")

# === TryStar
try:
    raise ExceptionGroup("all", [ValueError("no")])
except* ValueError as group:
    print(len(group.exceptions))

# === Assert
n = 1
assert n == 1, "one"
print(n)

# === Import
import math

print(math.pi)

# === ImportFrom
from math import pi as number

print(number)

# === Global
n = 1


def f() -> None:
    global n
    n += 1


f()
print(n)

# === Nonlocal
def f() -> int:
    n = 1

    def g() -> None:
        nonlocal n
        n += 1

    g()
    return n


print(f())

# === Expr
print("alone")

# === Pass
def f() -> None:
    pass


print(f())

# === Break
while True:
    break
print("out")

# === Continue
for i in range(3):
    if i == 1:
        continue
    print(i)

# === BoolOp
n = 1
print(n and 2 or 3)

# === NamedExpr
if (n := 2) > 1:
    print(n)

# === BinOp
n = 1
print(n + 2)

# === UnaryOp
n = 1
print(-n)

# === Lambda
from collections.abc import Callable

f: Callable[[int], int] = lambda n: n + 1
print(f(1))

# === IfExp
n = 1
print("one" if n == 1 else "other")

# === Dict
print({"a": 1, **{"b": 2}})

# === Set
print({1})

# === ListComp
print([n * n for n in range(4) if n])

# === SetComp
print(len({n % 2 for n in range(4)}))

# === DictComp
print({n: n * n for n in range(3)})

# === GeneratorExp
print(sum(n * n for n in range(4)))

# === Await
import asyncio


async def f() -> int:
    return 1


async def main() -> None:
    print(await f())


asyncio.run(main())

# === Yield
from collections.abc import Iterator


def f() -> Iterator[int]:
    yield 1
    yield 2


print(list(f()))

# === YieldFrom
from collections.abc import Iterator


def f() -> Iterator[int]:
    yield from [1, 2]


print(list(f()))

# === Compare
n = 1
print(0 < n <= 2)

# === Call
print(max(1, 2))

# === FormattedValue
n = 3
print(f"{n:04}")

# === Interpolation
n = 3
print(t"{n}".interpolations[0].value)

# === JoinedStr
n = 3
print(f"n is {n!r}")

# === TemplateStr
n = 3
print(t"n is {n}".strings)

# === Constant
print(1, 2.5, "a", b"b", True, None, 3j)

# === Attribute
class A:
    def __init__(self) -> None:
        self.n = 1


a = A()
a.n = 2
print(a.n)

# === Subscript
xs = [1, 2]
print(xs[1])

# === Starred
first, *rest = [1, 2, 3]
print(first, rest, [*rest, 4])

# === Name
n = 1
print(n)

# === List
print([1, 2])

# === Tuple
print((1, "a"))

# === Slice
xs = [1, 2, 3, 4]
print(xs[::2], xs[1:3], xs[-1:])

# === And
n = 1
print(n > 0 and n < 2)

# === Or
n = 1
print(n > 5 or n < 2)

# === Add
n = 5
print(n + 2)

# === Sub
n = 5
print(n - 2)

# === Mult
n = 5
print(n * 2)

# === MatMult
class A:
    def __matmul__(self, other: "A") -> int:
        return 1


print(A() @ A())

# === Div
n = 5
print(n / 2)

# === Mod
n = -5
print(n % 3)

# === Pow
n = 5
print(n**2)

# === LShift
n = 5
print(n << 2)

# === RShift
n = 5
print(n >> 2)

# === BitOr
n = 5
print(n | 2)

# === BitXor
n = 5
print(n ^ 1)

# === BitAnd
n = 5
print(n & 4)

# === FloorDiv
n = -5
print(n // 2)

# === Invert
n = 5
print(~n)

# === Not
n = 5
print(not n)

# === UAdd
n = 5
print(+n)

# === USub
n = 5
print(-n)

# === Eq
n = 5
print(n == 5)

# === NotEq
n = 5
print(n != 5)

# === Lt
n = 5
print(n < 5)

# === LtE
n = 5
print(n <= 5)

# === Gt
n = 5
print(n > 5)

# === GtE
n = 5
print(n >= 5)

# === Is
xs = [1]
ys = xs
print(xs is ys)

# === IsNot
xs = [1]
print(xs is not None)

# === In
print(2 in [1, 2])

# === NotIn
print(2 not in [1, 2])

# === comprehension
print([(a, b) for a in range(2) for b in range(2) if a != b])

# === ExceptHandler
try:
    print([1][5])
except (IndexError, KeyError) as error:
    print(error)

# === arguments
def f(a: int, /, b: int = 2, *rest: int, c: int = 3, **more: int) -> int:
    return a + b + sum(rest) + c + sum(more.values())


print(f(1), f(1, 2, 3, c=4, d=5))

# === arg
def f(a: int) -> int:
    return a


print(f(1))

# === keyword
def f(a: int) -> int:
    return a


print(f(a=1))

# === alias
import math as m

print(m.pi)

# === withitem
import tempfile

with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
    print(a == b)

# === match_case
n = 3
match n:
    case 1:
        print("one")
    case k if k > 2:
        print("more")

# === MatchValue
text = "a"
match text:
    case "a":
        print("found")

# === MatchSingleton
n: int | None = None
match n:
    case None:
        print("none")

# === MatchSequence
xs = [1, 2]
match xs:
    case [1, b]:
        print(b)

# === MatchMapping
d = {"a": 1}
match d:
    case {"a": n}:
        print(n)

# === MatchClass
from dataclasses import dataclass


@dataclass
class P:
    x: int


match P(3):
    case P(x=n):
        print(n)

# === MatchStar
xs = [1, 2, 3]
match xs:
    case [first, *rest]:
        print(first, rest)

# === MatchAs
xs = [1, 2]
match xs:
    case [_, _] as whole:
        print(whole)

# === MatchOr
n = 2
match n:
    case 1 | 2:
        print("small")

# === TypeVar
def f[T](x: T) -> T:
    return x


print(f(1), f("a"))

# === ParamSpec
from collections.abc import Callable


def twice[**P](f: Callable[P, int]) -> Callable[P, int]:
    def g(*args: P.args, **kwargs: P.kwargs) -> int:
        return 2 * f(*args, **kwargs)

    return g


@twice
def add(a: int, b: int) -> int:
    return a + b


print(add(1, 2))

# === TypeVarTuple
def f[*Ts](*args: *Ts) -> tuple[*Ts]:
    return args


print(f(1, "a"))
