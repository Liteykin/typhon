"""Bases for which Python finds no order."""


class A:
    x = 1


class B(A):
    y = 2


class C(A, B):
    pass


class D(B, A, B):
    pass


class E(B, A):
    pass


class F(A):
    z = 3


class G(E, F):
    pass


class H(F, E):
    pass


class I(G, H):
    pass
