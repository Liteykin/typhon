"""The name after `as` once its `except` is over, and arguments of exceptions."""


def f() -> None:
    try:
        print(1)
    except ValueError as e:
        print(e)
    print(e)


def g(e: int) -> None:
    try:
        print(1)
    except ValueError as e:
        print(e)


def h() -> int:
    try:
        x = int("3")
    except ValueError:
        print("no")
    return x


def i() -> int:
    try:
        x = int("3")
    except ValueError:
        return 0
    return x


def j() -> int:
    try:
        return int("3")
    except ValueError:
        print("no")


def k() -> int:
    raise ValueError("x")
    return 3


class E(Exception):
    def __init__(self, code: int) -> None:
        super().__init__("e")
        self.code = code


def l() -> None:
    raise E


def m() -> None:
    raise E("text")


def n() -> None:
    raise ValueError(text="x")


def o() -> None:
    raise ValeError("x")


def p() -> None:
    try:
        pass
    except ValeError:
        pass


def r(e: Exception) -> str:
    return e.args[0]


def s(e: Exception) -> str:
    return e.message
