"""An exception leaves four calls, and each `finally` on the way runs."""


def f(n: int) -> None:
    try:
        if n == 0:
            raise ValueError("deep")
        f(n - 1)
    finally:
        print("leaving", n)


try:
    f(2)
except ValueError as e:
    print("got", e)
f(3)
