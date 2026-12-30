"""Bases that no class can have, and two that only fit alone."""

class B(bool):
    pass


class A(list[int]):
    pass


class C(dict[int, int]):
    pass


class D(A, C):
    pass


class Odd(Exception, list[int]):
    pass


class Range(range):
    pass
