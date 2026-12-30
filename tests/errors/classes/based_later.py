"""Built-in types that can only be a base later."""

class P(tuple[int, int]):
    pass


class F(frozenset[int]):
    pass


class Y(bytes):
    pass


class Z(bytearray):
    pass


class C(complex):
    pass


class R(range):
    pass
