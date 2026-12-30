"""`except` with something that is no exception, and `raise` of the same."""


class Odd:
    pass


class Wrong(Exception):
    pass


def f(kind: type[Exception], value: int) -> None:
    try:
        print(1 // value)
    except Odd:
        print("odd")
    except int:
        print("int")
    except (Wrong, Odd):
        print("both")
    except value:
        print("value")
    try:
        print(1 // value)
    except (ValueError, 5):
        print("five")
    raise Odd()


def g() -> None:
    raise Odd


def h(value: int) -> None:
    raise value


f(ValueError, 1)
g()
h(5)
