"""Attributes that only some objects have, in unions, protocols, generic classes and data classes."""

import sys
from dataclasses import dataclass
from typing import Protocol

n = len(sys.argv)


class Named(Protocol):
    name: str


class P:
    def __init__(self) -> None:
        self.name = "p"


class Q:
    def __init__(self, x: int) -> None:
        self.k = 1.5
        if x > 1:
            self.name = "q"


def f(v: Named) -> str:
    return v.name


def g(v: P | Q) -> str:
    return v.name


def h(v: P | Q) -> None:
    v.name += "!"


def d(v: P | Q) -> None:
    del v.name


def tell(what: str) -> None:
    print(what)


for v in [P(), Q(n), Q(n + 1)]:
    try:
        print(f(v))
    except AttributeError as e:
        print(e)
    try:
        print(g(v))
    except AttributeError as e:
        print(e)
    try:
        h(v)
        print(v.name)
        d(v)
        d(v)
    except AttributeError as e:
        print(e)
    v.name = "new"
    print(f(v), g(v))


class Box[T]:
    def __init__(self, v: T) -> None:
        self.v = v

    def take(self) -> T:
        v = self.v
        del self.v
        return v


b = Box([1, 2])
print(b.take())
c = Box("x")
for i in range(2):
    try:
        print(c.take())
    except AttributeError as e:
        print(repr(e))
b.v = [3]
b.v.append(4)
print(b.take())


class Node:
    def __init__(self, v: int) -> None:
        self.v = v

    def link(self, other: "Node") -> None:
        self.next = other


a = Node(1)
a.link(Node(2))
a.next.link(Node(3))
x = a
while True:
    print(x.v)
    try:
        x = x.next
    except AttributeError:
        break


@dataclass
class D:
    a: int

    def go(self) -> None:
        self.extra = self.a * 2


p, q = D(1), D(1)
p.go()
print(p == q, p, q, p.extra)
q.go()
print(q.extra)
del p.extra


class Slots:
    __slots__ = ("m", "k")

    def __init__(self, k: int) -> None:
        self.k = k

    def more(self) -> None:
        self.m = [self.k]


s = Slots(3)
try:
    del s.k
    del s.k
except AttributeError as e:
    print(e)
s.k = 4
s.more()
del s.k
print(s.m)
try:
    print(s.k)
except AttributeError as e:
    print(e)


class E(Exception):
    def __init__(self, code: int) -> None:
        super().__init__("code")
        if code > 1:
            self.code = code
        self.note = [code]


for e2 in [E(n), E(n + 1)]:
    try:
        raise e2
    except E as x2:
        try:
            print(x2.note, x2.code)
        except AttributeError as y:
            print(y)
for r in [q, p]:
    try:
        print(r.extra)
    except AttributeError as missing:
        print(missing)
