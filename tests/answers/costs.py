"""One of everything that `why` and `show` can talk about."""

LIMIT: int = 5
total = 0


def area(width: int, height: int) -> int:
    return width * height


def fib(n: int) -> int:
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def unused(x: int) -> int:
    return x // (x - 1)


def squares(n: int) -> int:
    assert 0 <= n < 1_000_000, "too many"
    out = 0
    for i in range(n):
        out += i * i
        out = out ^ area(i, LIMIT)
    return out


def mixed(n: int, by: int) -> float:
    out = 0.0
    i = 1
    while i < n:
        out += 1 / i + 2.5**i
        i += 1
        out = out // 3.0
        out += n % by
    return out


def report(n: int) -> None:
    print("step", n, "of", LIMIT)


for step in range(2, LIMIT):
    report(step)
    total += squares(1000)
    print(total, mixed(100, step), fib(20))
