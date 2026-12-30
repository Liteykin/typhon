"""Protocols with code of their own, below each other, as `ClassVar`, and with type parameters."""

from collections.abc import Callable, Iterator
from dataclasses import dataclass
from enum import Enum
from typing import Protocol, Self, TypeVar, runtime_checkable

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)
T_contra = TypeVar("T_contra", contravariant=True)


class Getter(Protocol[T_co]):
    def get(self) -> T_co: ...


class Sink(Protocol[T_contra]):
    def send(self, value: T_contra, /) -> None: ...


class Logger(Protocol):
    level: int

    def log(self, text: str) -> None: ...

    def warn(self, text: str) -> None:
        self.log("warning: " + text)


class Printer:
    def __init__(self, level: int = 0) -> None:
        self.level = level

    def log(self, text: str) -> None:
        print(f"[{self.level}] {text}")

    def warn(self, text: str) -> None:
        print("own", text)


class Memory(Logger):
    def __init__(self) -> None:
        self.level = 7
        self.lines: list[str] = []

    def log(self, text: str) -> None:
        self.lines.append(text)


class One:
    def __init__(self, value: int) -> None:
        self.value = value

    def get(self) -> int:
        return self.value


@dataclass
class Pair:
    a: int
    b: str

    def get(self) -> str:
        return self.b * self.a


class Printing:
    def send(self, value: str) -> None:
        print("sent", value)


def read(g: Getter[int]) -> int:
    return g.get()


def text(g: Getter[str]) -> str:
    return g.get()


def push(s: Sink[str], values: list[str]) -> None:
    for value in values:
        s.send(value)


def work(log: Logger, count: int) -> None:
    for i in range(count):
        log.log(f"step {i}")
    log.warn("done")
    log.level += 1


print(read(One(4)), text(Pair(2, "ab")))
push(Printing(), ["x", "y"])
memory = Memory()
for log in (Printer(), Printer(3), memory):
    work(log, 2)
    print(log.level)
print(memory.lines)


class Service:
    def __init__(self, log: Logger, clock: Callable[[], int]) -> None:
        self.log = log
        self.clock = clock
        self.others: dict[str, Logger] = {}

    def run(self) -> None:
        self.log.log(str(self.clock()))
        for name, other in self.others.items():
            other.log(name)


class Clock:
    def __init__(self) -> None:
        self.now = 0

    def __call__(self) -> int:
        self.now += 5
        return self.now


s = Service(memory, Clock())
s.others["p"] = Printer(9)
s.others["m"] = memory
s.run()
s.run()
print(memory.lines)


class Animal:
    def __init__(self, name: str) -> None:
        self.name = name

    def speak(self) -> str:
        return "..."


class Dog(Animal):
    def speak(self) -> str:
        return f"{self.name} says woof"


class Robot:
    def __init__(self) -> None:
        self.name = "R2"

    def speak(self) -> str:
        return "beep"


class Speaker(Protocol):
    @property
    def name(self) -> str: ...

    def speak(self) -> str: ...


def chorus(all: list[Speaker]) -> str:
    return ", ".join(sorted((one.speak() for one in all), key=len))


speakers: list[Speaker] = [Dog("Rex"), Robot(), Animal("cat")]
print(chorus(speakers), [s.name for s in speakers])
animals: list[Animal] = [Dog("Fido"), Animal("?")]
for a in animals:
    if isinstance(a, Dog):
        print("dog", a.speak())
first: Speaker = animals[0]
print(first.speak(), first is animals[0], first == animals[1])
match first:
    case Dog(name=n):
        print("matched", n)
    case _:
        print("no")


@runtime_checkable
class HasItems(Protocol):
    def items(self) -> list[int]: ...


class Box:
    def items(self) -> list[int]:
        return [1, 2]


class Color(Enum):
    RED = 1


def count(x: Box | Color | Robot) -> int:
    return len(x.items()) if isinstance(x, HasItems) else -1


print(count(Box()), count(Color.RED), count(Robot()))


class Copy(Protocol):
    def copy(self) -> Self: ...


class Doc:
    def __init__(self, n: int) -> None:
        self.n = n

    def copy(self) -> "Doc":
        return Doc(self.n + 1)


def twice[C: Copy](x: C) -> C:
    return x.copy().copy()


print(twice(Doc(1)).n, twice([1, 2]))
