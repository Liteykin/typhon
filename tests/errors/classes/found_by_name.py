"""What can't be found by a name that only the running program knows."""


class A:
    x = 1

    @property
    def p(self) -> int:
        return 5

    def many(self, *xs: int, **more: int) -> int:
        return len(xs)


class B:
    y = "a"


def show(value: A | type[B], name: str) -> None:
    print(getattr(value, name))
