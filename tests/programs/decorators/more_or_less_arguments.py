"""Functions with a parameter more or less than another one: `Concatenate`."""
from collections.abc import Callable
from typing import Concatenate


class Request:
    def __init__(self, user: str) -> None:
        self.user = user


def with_request[**P, R](function: Callable[Concatenate[Request, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function(Request("ann"), *args, **kwargs)

    return inner


def logged[**P, R](function: Callable[P, R]) -> Callable[Concatenate[str, P], R]:
    def inner(label: str, *args: P.args, **kwargs: P.kwargs) -> R:
        print("call", label)
        return function(*args, **kwargs)

    return inner


@with_request
def greet(request: Request, times: int, end: str) -> str:
    return f"hello {request.user}" * times + end


@with_request
def leave(request: Request) -> None:
    print("bye", request.user)


@logged
def add(a: int, b: int) -> int:
    return a + b


def main() -> None:
    print(greet(2, "!"))
    leave()
    print(add("sum", 1, 2))


main()
