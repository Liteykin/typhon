"""An exception with its own `__str__`, which leaves through a `finally`."""


class Bad(Exception):
    def __init__(self, code: int) -> None:
        self.code = code

    def __str__(self) -> str:
        return "code " + str(100 // self.code)


def go(n: int) -> None:
    raise Bad(n)


try:
    go(5)
except Bad as e:
    print(e)
try:
    go(3)
except ValueError:
    print("no")
finally:
    print("bye")
