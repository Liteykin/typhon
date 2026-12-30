"""What Python can do here, and this version can't, is known before the program starts."""


def root(x: float) -> float:
    return x**0.5


def power(n: int) -> int:
    return 2**n


x = -8.0
n = -1
print(root(x), power(n))
print(root(2.0), power(5))
