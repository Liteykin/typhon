"""Values that are one of several classes."""

import sys


class A:
    pass


class B:
    pass


def show(x: str | type[A] | type[B] | None) -> str:
    if isinstance(x, str):
        return "text"
    return f"{x}"


class C(B):
    pass


def name(x: type[A] | type[B]) -> str:
    return "A" if x == A else "B"


def text(x: type[A] | type[B]) -> str:
    return f"{x}" + str(x)


all: list[type[A] | type[B]] = [A, B]
print(show(str(len(sys.argv))), show(A), show(B), show(C), show(None), [name(kind) for kind in all])
print(text(B), text(A))
print(all[0] == all[1], all[1] == B, A in all)


def which(kind: type[A] | type[B] | None, other: type[A] | None) -> str:
    found = "A" if kind is A else "B" if B == kind else "C" if C is kind else "something else"
    return f"{found} {kind is not A} {kind != B} {other is A} {A == other} {kind is None}"


kinds: list[type[A] | type[B] | None] = [A, B, C, None]
for kind in kinds:
    print(which(kind, A), which(kind, None))
