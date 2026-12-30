"""A test of an attribute of a class holds until something sets it."""


class C:
    n: int | None = None
    m: int | None = None

    @classmethod
    def a(cls) -> int:
        if cls.n is None:
            cls.n = 1
        return cls.n

    @staticmethod
    def b() -> int:
        if C.m is None:
            C.m = 1
        return C.m

    @classmethod
    def c(cls) -> int:
        if cls.m is not None:
            return cls.m
        return 0


print(C.a(), C.b(), C.c())
