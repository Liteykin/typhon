"""Calls of something that is an `Any`: the program finds out what it is and what it takes."""

import sys
from collections.abc import Callable
from typing import Any


class Node:
    pass


class Num(Node):
    def __init__(self, value: int) -> None:
        self.value = value


class Add(Node):
    def __init__(self, left: Node, right: Node) -> None:
        self.left = left
        self.right = right


class Neg(Node):
    def __init__(self, inner: Node) -> None:
        self.inner = inner


class Visitor:
    def visit(self, node: Node) -> int:
        method = "visit_" + type(node).__name__
        return getattr(self, method, self.generic_visit)(node)

    def generic_visit(self, node: Node) -> int:
        print("no visitor for", type(node).__name__)
        return 0


class Evaluator(Visitor):
    def visit_Num(self, node: Num) -> int:
        return node.value

    def visit_Add(self, node: Add) -> int:
        return self.visit(node.left) + self.visit(node.right)


class Commands:
    def __init__(self) -> None:
        self.count = 0

    def do_add(self, amount: int) -> str:
        self.count += amount
        return "added"

    def do_show(self, amount: int) -> str:
        return f"{self.count} {amount}"

    def do_nothing(self, amount: int) -> None:
        self.count = amount

    def run(self, command: str, amount: int) -> object:
        handler = getattr(self, f"do_{command}", None)
        if handler is None:
            return "unknown " + command
        return handler(amount)


class Adder:
    def __init__(self, by: int) -> None:
        self.by = by

    def __call__(self, n: int = 5) -> int:
        return n + self.by


def total(*numbers: int, start: int = 0) -> int:
    return sum(numbers, start)


def shout(text: str, end: str = "!") -> str:
    return text.upper() + end


def fail(n: int) -> int:
    raise ValueError(f"no {n}")


print(Evaluator().visit(Add(Num(1), Add(Num(2), Neg(Num(3))))))
commands = Commands()
for word in ["add", "add", "show", "other", "nothing", "show"]:
    print(commands.run(word, 2**70 if word == "add" else 5))

n = len(sys.argv)
things: list[Any] = [Adder(n), total, lambda k: k * 2, fail, 5, "text", None, Num(1)]
for thing in things:
    try:
        print(type(thing).__name__, callable(thing), thing(n + 1))
    except (TypeError, ValueError) as error:
        print(type(error).__name__, error)
some: Any = shout if n < 5 else total
print(some("a"), some("b", end="?"), some(end=".", text="c"))
some = total if n < 5 else shout
print(some(), some(1, 2, 3), some(1, start=2**65))
some = Adder(3)
print(some(), some(n=4))


def call(f: Any) -> None:
    if callable(f):
        print("result", f(3))
    else:
        print("no", f)


def two(count: int) -> str:
    return "n" * count


class Holder:
    def __init__(self, f: Callable[[int], int] | Callable[[int], str]) -> None:
        self.f = f

    def swap(self, is_first: bool) -> None:
        self.f = fail if is_first else two


more: list[Any] = [two, 5, "x", None, lambda k: [k]]
for f in more:
    call(f)
one_of: Callable[[int], int] | Callable[[int], str] = fail if n > 4 else two
print(one_of(4))
holder = Holder(lambda k: k + 1)
print(holder.f(1))
holder.swap(n > 4)
print(holder.f(2))
