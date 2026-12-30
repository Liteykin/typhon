"""A method that sets an attribute back to `None` between two tests of it."""


class A:
    def __init__(self) -> None:
        self.x: int | None = 1

    def reset(self) -> None:
        self.x = None

    def run(self) -> int:
        if self.x is not None:
            self.reset()
            if self.x is not None:
                return self.x
            return -1
        return 0

    def run2(self) -> int:
        self.x = 3
        self.reset()
        if self.x is None:
            return -1
        return self.x

    def run3(self) -> int:
        self.x = 3
        self.reset()
        if self.x:
            return self.x
        return -5

    def run4(self) -> int:
        self.x = 3
        self.reset()
        if not self.x or self.x == 4:
            return 7
        return -5


print(A().run(), A().run2(), A().run3(), A().run4())
