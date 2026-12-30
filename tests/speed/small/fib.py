"""The numbers of Fibonacci with two calls each: how much a call costs."""


def fib(n: int) -> int:
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


print(fib(35))
