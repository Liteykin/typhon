"""Built-in types that are never a base."""

class R(range):
    pass


class M(memoryview):
    pass


class S(slice):
    pass


class B(bool):
    pass
