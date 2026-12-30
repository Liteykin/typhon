"""Closures and functions in variables, lists, dictionaries, attributes and unions."""

from collections.abc import Callable, Iterator
from dataclasses import dataclass, field
from typing import Callable as C


def counter() -> Callable[[], int]:
    count = 0

    def step() -> int:
        nonlocal count
        count += 1
        return count

    return step


a, b = counter(), counter()
print(a(), a(), b(), a(), b())


def double(x: int) -> int:
    return 2 * x


def inc(x: int) -> int:
    return x + 1


def compose(f: Callable[[int], int], g: Callable[[int], int]) -> Callable[[int], int]:
    return lambda x: f(g(x))


print(compose(double, inc)(5), compose(inc, double)(5))


def helper(x: int) -> int:
    return x + 11


print([f() for f in [lambda i=i: i * i for i in range(5)]])
fs: list[Callable[[int], int]] = [helper, double, inc]
print([f(9) for f in fs], fs[0].__name__, compose(helper, inc)(0))
f = helper
print(f(1))
f = inc
print(f(1))


@dataclass
class Op:
    name: str
    run: Callable[[float, float], float]
    level: int = 1


ops = [Op("add", lambda a, b: a + b), Op("mul", lambda a, b: a * b, 2), Op("sub", lambda a, b: a - b)]
for op in ops:
    print(op.name, op.run(3.0, 4.5), op.level)


def maybe(cb: Callable[[int], int] | None = None, n: int = 3) -> int:
    if cb is None:
        return n
    return cb(n)


print(maybe(), maybe(lambda v: v * 10), maybe(n=4), maybe(cb=lambda v: -v, n=9))


def with_default(f: Callable[[int], int] = lambda q: q + 100) -> int:
    return f(1)


print(with_default(), with_default(lambda q: q))


def safe(f: Callable[[int], int], x: int) -> str:
    try:
        return str(f(x))
    except ZeroDivisionError as e:
        return f"error: {e}"
    finally:
        print("done", x)


print(safe(lambda v: 10 // v, 2), safe(lambda v: 10 // v, 0))


def raiser(kind: str) -> Callable[[], None]:
    def go() -> None:
        if kind == "value":
            raise ValueError("v")
        raise KeyError(kind)

    return go


for kind in ["value", "other"]:
    try:
        raiser(kind)()
    except (ValueError, KeyError) as e:
        print(type(e).__name__, e)


def gen(n: int) -> Iterator[Callable[[], int]]:
    base = 10
    for i in range(n):
        yield lambda i=i: base + i
        base += 1


print([f() for f in gen(3)])
print([f() for f in list(gen(3))])


class Memo:
    def __init__(self, f: C[[int], int]) -> None:
        self.f = f
        self.known: dict[int, int] = {}

    def __call__(self, x: int) -> int:
        if x not in self.known:
            self.known[x] = self.f(x)
        return self.known[x]


calls = 0


def slow(x: int) -> int:
    global calls
    calls += 1
    return x * x


memo = Memo(slow)
print(memo(3), memo(3), memo(4), calls)


def swap(a: Callable[[], str], b: Callable[[], str], n: int) -> str:
    for _ in range(n):
        a, b = b, a
    return a() + b()


print(swap(lambda: "a", lambda: "b", 3))


def same(f: Callable[[int], int], g: Callable[[int], int]) -> bool:
    return f is g


print(same(slow, slow), same(slow, lambda v: v), slow is slow, slow == slow, slow != slow)


def opt(x: int | None, f: Callable[[int | None], int]) -> int:
    return f(x)


print(opt(None, lambda v: 0 if v is None else v), opt(5, lambda v: 0 if v is None else v))


def ret_none(f: Callable[[int], int | None]) -> list[int | None]:
    return [f(i) for i in range(3)]


def only_even(x: int) -> int | None:
    return x if x % 2 == 0 else None


def always(x: int) -> int:
    return x * 7


print(ret_none(only_even), ret_none(always), ret_none(lambda v: None))


@dataclass
class Event:
    name: str
    level: int


class Bus:
    def __init__(self) -> None:
        self.handlers: dict[str, list[Callable[[Event], bool]]] = {}
        self.log: list[str] = []

    def on(self, name: str, handler: Callable[[Event], bool]) -> Callable[[], None]:
        self.handlers.setdefault(name, []).append(handler)

        def off() -> None:
            self.handlers[name] = [h for h in self.handlers[name] if h is not handler]
            self.log.append(f"off {name}")

        return off

    def emit(self, event: Event) -> int:
        count = 0
        for handler in self.handlers.get(event.name, []):
            if handler(event):
                count += 1
        return count


bus = Bus()
loud: list[Event] = []


def note(e: Event) -> bool:
    loud.append(e)
    return e.level > 3


off1 = bus.on("a", note)
off2 = bus.on("a", lambda e: e.level > 1)
bus.on("b", lambda e: bus.emit(Event("a", e.level + 1)) == 2)
print(bus.emit(Event("a", 2)), bus.emit(Event("b", 3)), bus.emit(Event("b", 1)), bus.emit(Event("c", 1)))
off1()
print(bus.emit(Event("a", 9)), len(loud), bus.log)
off2()
print(bus.emit(Event("a", 9)), len(loud), bus.log)


@dataclass
class Task:
    name: str
    run: Callable[[], str] = field(default=lambda: "nothing")
    after: list["Task"] = field(default_factory=lambda: [])


t = Task("t", after=[Task("u", lambda: "u ran")])
print(t.run(), [a.run() for a in t.after])


def cached(f: Callable[[int], int]) -> Callable[[int], int]:
    known: dict[int, int] = {}

    def inner(n: int) -> int:
        if n in known:
            return known[n]
        known[n] = f(n)
        return known[n]

    return inner


def fib(n: int) -> int:
    return n if n < 2 else fast(n - 1) + fast(n - 2)


fast = cached(fib)
print(fast(50), fast(90))


def deep(n: int) -> Callable[[], int]:
    f: Callable[[], int] = lambda: 0
    for i in range(n):
        f = (lambda g, i: lambda: g() + i)(f, i)
    return f


print(deep(100)())
