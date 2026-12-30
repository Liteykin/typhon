"""A comprehension that sets a variable which functions share."""


def rows[A](*xs: A) -> tuple[A, ...]:
    return xs


def pair(a: int, b: int) -> int:
    return a * 1000 + b


def a(p: int) -> None:
    def show() -> int:
        return p

    print([rows(p, (p := 16)) for c in range(2)], p, show())


def b(p: int) -> None:
    def show() -> int:
        return p

    print([pair(p, (p := 16)) for c in range(2)], p, show())


def c(p: int) -> None:
    def show() -> int:
        return p

    print([p for c in range(2) if (p := p + 1)], p, show())


def d(p: int) -> None:
    def show() -> int:
        return p

    print([p + (p := 16) for c in range(2)], p, show())


def e(p: int) -> None:
    def show() -> int:
        return p

    print([[p, (p := 16)] for c in range(2)], p, show())


def f(n: int) -> None:
    p = n

    def show() -> int:
        return p

    print([[p, (p := 16)] for c in range(2)], p, show())
    for c in range(2):
        print([p, (p := c)], p, show())


def g(p: int) -> None:
    def show() -> int:
        return p

    print([p, (p := 17), p, show()], p)
    print([p, (p := 18), p, show()], p)
    for c in range(2):
        print([p, (p := c), p, show()], p)


a(100)
b(100)
c(100)
d(100)
e(100)
f(100)
g(100)
