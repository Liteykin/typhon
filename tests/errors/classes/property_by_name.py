"""A property of a class, found by a name that only the running program knows."""


class A:
    @property
    def p(self) -> int:
        return 5


print(getattr(A, "p" + ""))
