"""`hasattr` for what a base with type parameters has."""


class B[T]:
    def __init__(self, x: T) -> None:
        self.x = x

    def show(self) -> T:
        return self.x


class S(B[int]):
    pass


s = S(1)
print(hasattr(s, "x"), hasattr(s, "show"), hasattr(s, "nope"))
