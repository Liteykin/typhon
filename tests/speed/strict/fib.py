"""The numbers of Fibonacci with two calls each: how much a call costs."""


def fib(n: int) -> int:
    if n < 2:
        return n
    before, last = fib(n - 2), fib(n - 1)
    assert 0 <= before <= 1_000_000_000_000 and 0 <= last <= 1_000_000_000_000
    return last + before


print(fib(35))
