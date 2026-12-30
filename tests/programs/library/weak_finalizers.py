"""weakref.finalize and WeakMethod: what runs once an object is gone, or at the end of the program."""

import atexit
import weakref
from typing import Callable


class Thing:
    def __init__(self, name: str) -> None:
        self.name = name

    def __repr__(self) -> str:
        return f"Thing({self.name})"

    def hello(self, greeting: str = "hello") -> str:
        return f"{greeting} {self.name}"

    def grow(self) -> None:
        self.name += "!"


def add(a: int, b: int = 1) -> int:
    print("adding", a, b)
    return a + b


def fail(why: str) -> None:
    raise ValueError(why)


thing = Thing("a")
first = weakref.finalize(thing, print, "gone", 1, sep="-")
print(first.alive, first.atexit)
print(first())
print(first.alive, first(), first.atexit)
second = weakref.finalize(thing, add, 20, b=22)
print(second(), second())
third = weakref.finalize(thing, print, "never")
print(third.detach() is not None, third.detach() is None, third(), third.alive)
early = weakref.finalize(thing, print, "registered first")
late = weakref.finalize(thing, print, "registered last")
del thing
print(early.alive, late.alive)

other = Thing("b")
weakref.finalize(other, print, "at the end, first")
weakref.finalize(other, print, "at the end, second")
quiet = weakref.finalize(other, print, "not at the end")
quiet.atexit = False
print(quiet.atexit, quiet.alive)
failing = Thing("c")
weakref.finalize(failing, fail, "nobody sees this")
del failing
print("goes on")
atexit.register(print, "atexit, before")


class Pool:
    def __init__(self) -> None:
        self.free: list[int] = []

    def back(self, number: int) -> None:
        self.free.append(number)

    def take(self) -> Thing:
        found = Thing(str(len(self.free)))
        weakref.finalize(found, self.back, len(self.free))
        return found


pool = Pool()
one, two = pool.take(), pool.take()
print(pool.free)
del one
print(pool.free)
two = pool.take()
print(pool.free)

method = weakref.WeakMethod(other.hello)
found = method()
if found is not None:
    print(found("hi"), found("bye"))
print(method == weakref.WeakMethod(other.hello), method == weakref.WeakMethod(other.hello, None), method != method)
print(hash(method) == hash(other), method == weakref.WeakMethod(Thing("d").hello))


def called(name: str) -> Callable[[weakref.WeakMethod[Thing, Callable[[], None]]], None]:
    return lambda gone: print("the object of", name, "is gone", gone() is None)


short = Thing("e")
grow = weakref.WeakMethod(short.grow, called("grow"))
again = weakref.WeakMethod(short.grow)
if (run := grow()) is not None:
    run()
    del run
print(short, grow == again)
del short
print(grow() is None, grow == again, grow == grow)


class Signal:
    """Calls the methods of all objects that are still there."""

    def __init__(self) -> None:
        self.methods: list[weakref.WeakMethod[Thing, Callable[[], None]]] = []

    def connect(self, method: weakref.WeakMethod[Thing, Callable[[], None]]) -> None:
        self.methods.append(method)

    def send(self) -> int:
        count = 0
        for method in self.methods:
            function = method()
            if function is not None:
                function()
                count += 1
        return count


signal = Signal()
x, y = Thing("x"), Thing("y")
signal.connect(weakref.WeakMethod(x.grow))
signal.connect(weakref.WeakMethod(y.grow))
print(signal.send(), x, y)
del x
print(signal.send(), y)
print("done")
