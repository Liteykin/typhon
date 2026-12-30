"""A function raises in the middle of a list comprehension."""


def f(n: int) -> int:
    if n < 0:
        raise ValueError(n)
    return n


xs = [f(i) for i in range(3)]
print(xs)
ys = [f(1 - i) for i in range(3)]
print(ys)
