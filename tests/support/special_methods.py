"""One small program for every special method of Python's data model, by its name."""

# === __new__
class A:
    def __new__(cls) -> "A":
        print("made")
        return super().__new__(cls)


A()

# === __init__
class A:
    def __init__(self, n: int) -> None:
        self.n = n


print(A(1).n)

# === __del__
class A:
    def __del__(self) -> None:
        print("gone")


a = A()
del a

# === __repr__
class A:
    def __repr__(self) -> str:
        return "A()"


print([A()])

# === __str__
class A:
    def __str__(self) -> str:
        return "an A"


print(A())

# === __bytes__
class A:
    def __bytes__(self) -> bytes:
        return b"A"


print(bytes(A()))

# === __format__
class A:
    def __format__(self, how: str) -> str:
        return f"A as {how}"


print(f"{A():text}")

# === __hash__
class A:
    def __hash__(self) -> int:
        return 5


print(hash(A()))

# === __bool__
class A:
    def __bool__(self) -> bool:
        return False


print(not A())

# === __getattr__
class A:
    def __getattr__(self, name: str) -> str:
        return name


print(A().other)

# === __getattribute__
class A:
    def __getattribute__(self, name: str) -> str:
        return name


print(A().other)

# === __setattr__
class A:
    def __setattr__(self, name: str, value: int) -> None:
        print(name, value)


A().n = 1

# === __delattr__
class A:
    def __delattr__(self, name: str) -> None:
        print(name)


a = A()
del a.n

# === __dir__
class A:
    def __dir__(self) -> list[str]:
        return ["a"]


print(dir(A()))

# === __get__
class D:
    def __get__(self, object: "A | None", owner: type) -> int:
        return 1


class A:
    d = D()


print(A().d)

# === __set__
class D:
    def __get__(self, object: "A | None", owner: type) -> int:
        return 1

    def __set__(self, object: "A", value: int) -> None:
        print("set", value)


class A:
    d = D()


A().d = 2

# === __delete__
class D:
    def __delete__(self, object: "A") -> None:
        print("deleted")


class A:
    d = D()


a = A()
del a.d

# === __set_name__
class D:
    def __set_name__(self, owner: type, name: str) -> None:
        print(name)


class A:
    d = D()

# === __init_subclass__
class A:
    def __init_subclass__(cls) -> None:
        print(cls.__name__)


class B(A):
    pass

# === __class_getitem__
class A:
    def __class_getitem__(cls, item: int) -> int:
        return item


print(A[1])

# === __call__
class A:
    def __call__(self, n: int) -> int:
        return n + 1


print(A()(1))

# === __len__
class A:
    def __len__(self) -> int:
        return 2


print(len(A()))

# === __length_hint__
from operator import length_hint


class A:
    def __length_hint__(self) -> int:
        return 2


print(length_hint(A()))

# === __getitem__
class A:
    def __getitem__(self, i: int) -> int:
        return i * 2


print(A()[3])

# === __setitem__
class A:
    def __setitem__(self, i: int, value: int) -> None:
        print(i, value)


A()[1] = 2

# === __delitem__
class A:
    def __delitem__(self, i: int) -> None:
        print(i)


a = A()
del a[1]

# === __missing__
class A(dict[str, int]):
    def __missing__(self, key: str) -> int:
        return len(key)


print(A()["abc"])

# === __iter__
from collections.abc import Iterator


class A:
    def __iter__(self) -> Iterator[int]:
        yield 1
        yield 2


print(list(A()))

# === __next__
class A:
    def __init__(self) -> None:
        self.n = 0

    def __iter__(self) -> "A":
        return self

    def __next__(self) -> int:
        if self.n == 2:
            raise StopIteration
        self.n += 1
        return self.n


print(list(A()))

# === __reversed__
from collections.abc import Iterator


class A:
    def __reversed__(self) -> Iterator[int]:
        yield 2
        yield 1


print(list(reversed(A())))

# === __contains__
class A:
    def __contains__(self, n: int) -> bool:
        return n == 1


print(1 in A())

# === __neg__
class A:
    def __neg__(self) -> int:
        return 1


print(-A())

# === __pos__
class A:
    def __pos__(self) -> int:
        return 1


print(+A())

# === __abs__
class A:
    def __abs__(self) -> int:
        return 1


print(abs(A()))

# === __invert__
class A:
    def __invert__(self) -> int:
        return 1


print(~A())

# === __complex__
class A:
    def __complex__(self) -> complex:
        return 1j


print(complex(A()))

# === __int__
class A:
    def __int__(self) -> int:
        return 1


print(int(A()))

# === __float__
class A:
    def __float__(self) -> float:
        return 1.5


print(float(A()))

# === __index__
class A:
    def __index__(self) -> int:
        return 1


print([5, 6][A()])

# === __round__
class A:
    def __round__(self, digits: int = 0) -> int:
        return digits


print(round(A(), 2))

# === __trunc__
import math


class A:
    def __trunc__(self) -> int:
        return 1


print(math.trunc(A()))

# === __floor__
import math


class A:
    def __floor__(self) -> int:
        return 1


print(math.floor(A()))

# === __ceil__
import math


class A:
    def __ceil__(self) -> int:
        return 1


print(math.ceil(A()))

# === __enter__
class A:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, *args: object) -> None:
        pass


with A() as n:
    print(n)

# === __exit__
from types import TracebackType


class A:
    def __enter__(self) -> None:
        pass

    def __exit__(
        self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None
    ) -> bool:
        print(repr(error))
        return True


with A():
    raise ValueError("no")

# === __match_args__
class A:
    __match_args__ = ("n",)

    def __init__(self) -> None:
        self.n = 1


match A():
    case A(n):
        print(n)

# === __buffer__
class A:
    def __buffer__(self, flags: int) -> memoryview:
        return memoryview(b"ab")


print(bytes(A()))

# === __await__
import asyncio
from collections.abc import Generator


class A:
    def __await__(self) -> Generator[None, None, int]:
        yield
        return 1


async def main() -> None:
    print(await A())


asyncio.run(main())

# === __aiter__
import asyncio


class A:
    def __aiter__(self) -> "A":
        return self

    async def __anext__(self) -> int:
        raise StopAsyncIteration


async def main() -> None:
    async for item in A():
        print(item)
    print("end")


asyncio.run(main())

# === __anext__
import asyncio


class A:
    async def __anext__(self) -> int:
        return 1


async def main() -> None:
    print(await anext(A()))


asyncio.run(main())

# === __aenter__
import asyncio


class A:
    async def __aenter__(self) -> int:
        return 1

    async def __aexit__(self, *args: object) -> None:
        pass


async def main() -> None:
    async with A() as n:
        print(n)


asyncio.run(main())

# === __aexit__
import asyncio


class A:
    async def __aenter__(self) -> None:
        pass

    async def __aexit__(self, *args: object) -> None:
        print("end")


async def main() -> None:
    async with A():
        print("in")


asyncio.run(main())
