"""Methods without `self` or `cls`, and functions that must return something."""


class A:
    def go() -> int:
        return 1

    @classmethod
    def make() -> int:
        return 1

    def stay(self) -> int:
        return


def f(x: int) -> int:
    if x:
        return
    return 1


def g(x: int) -> str:
    if x:
        return "a"


def h(x: int) -> int:
    print(x)
