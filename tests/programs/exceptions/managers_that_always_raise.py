"""An `__exit__` that never returns, after a `return`, a `break` or another exception."""

from typing import Never


class Late:
    def __enter__(self) -> "Late":
        return self

    def __exit__(self, kind: object, error: object, trace: object) -> Never:
        raise KeyError("exit")


def returned(x: int) -> None:
    with Late():
        print("in", x)
        if x == 1:
            return
        if x == 2:
            raise ValueError("inside")


def in_loop(x: int) -> None:
    for i in range(3):
        with Late():
            if i == x:
                break
            if i > x:
                continue
            print(i)


for x in range(3):
    try:
        returned(x)
    except KeyError as error:
        print(error, repr(error.__context__))
    try:
        in_loop(x)
    except KeyError as error:
        print(error, repr(error.__context__))
