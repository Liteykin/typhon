"""A name that gets values of several types keeps its place among the names that end with a function."""


class D:
    def __init__(self, n: int) -> None:
        self.n = n

    def __del__(self) -> None:
        print("  end", self.n)


def another_type_before() -> None:
    x = 0
    y = D(1)
    print(x, y.n)
    x = D(2)
    print(x.n)


def another_type_between() -> None:
    x = D(3)
    y = D(4)
    print(x.n, y.n)
    x = 5
    print(x)
    x = D(6)
    print(x.n)


def only_one_type() -> None:
    y = D(7)
    print(y.n)
    x = D(8)
    print(x.n)


def parameter(x: int, y: D) -> None:
    print(x, y.n)
    x: D = D(10)
    print(x.n)


def several() -> None:
    a = 1
    b = "b"
    c = D(11)
    print(a, b, c.n)
    b = D(12)
    a = D(13)
    print(a.n, b.n)


another_type_before()
another_type_between()
only_one_type()
parameter(1, D(9))
several()
x = 0
y = D(14)
print(x, y.n)
x = D(15)
z = D(16)
print(x.n, z.n)
