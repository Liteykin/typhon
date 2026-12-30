"""`raise` and `except` with what isn't an exception, or in an order that hides one."""


class Mine(ValueError):
    pass


class Other:
    pass


def f(x: int) -> int:
    try:
        return 10 // x
    except Exception:
        return 1
    except ZeroDivisionError:
        return 2


def g(x: int) -> int:
    try:
        return 10 // x
    except (ValueError, Mine) as e:
        return 1
    except Mine:
        return 3


def h() -> None:
    raise 3


def i() -> None:
    raise Other()


def j() -> None:
    raise "text"


def k() -> None:
    try:
        print(1)
    except int:
        print(2)


def l() -> None:
    try:
        print(1)
    except Other:
        print(2)
