"""Names of a class body that its methods and inner classes don't see."""


class C:
    class In:
        pass

    LIMIT = 4

    def f(self) -> int:
        return len([In()]) + LIMIT


class D:
    x = In()

    class In:
        pass


class H:
    LIMIT = 3

    class In:
        x: int = LIMIT


def g(c: C) -> None:
    c.In()
