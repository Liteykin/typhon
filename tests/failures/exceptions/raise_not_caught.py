"""An `except` for another kind of exception lets this one through."""


def a(x: int) -> int:
    return 10 // x


def b(x: int) -> int:
    try:
        return a(x)
    except ValueError:
        return 0


print(b(5))
print(b(0))
