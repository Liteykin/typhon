"""Decorators that give a function something: names, defaults and `*` with `Concatenate`."""
import functools
from collections.abc import Callable
from typing import Concatenate, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


class Connection:
    count = 0

    def __init__(self) -> None:
        Connection.count += 1
        self.number = Connection.count
        self.is_open = True

    def close(self) -> None:
        self.is_open = False


def connected(function: Callable[Concatenate[Connection, P], R]) -> Callable[P, R]:
    @functools.wraps(function)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        connection = Connection()
        try:
            return function(connection, *args, **kwargs)
        finally:
            connection.close()

    return wrapper


def named(function: Callable[P, R]) -> Callable[Concatenate[str, int, P], R]:
    def wrapper(name: str, times: int, *args: P.args, **kwargs: P.kwargs) -> R:
        for _ in range(times - 1):
            function(*args, **kwargs)
        print(name, times)
        return function(*args, **kwargs)

    return wrapper


@connected
def find(connection: Connection, table: str, limit: int = 10, *, where: str = "all") -> list[str]:
    return [f"{connection.number}:{table}:{limit}:{where}:{connection.is_open}"]


@connected
def save(connection: Connection, *rows: int) -> int:
    return connection.number + sum(rows)


@named
def show(text: str, end: str = "!") -> None:
    print(text + end)


@named
@connected
def both(connection: Connection, a: int, b: int = 2, *, c: int = 3) -> int:
    return connection.number * 1000 + a * 100 + b * 10 + c


class Store:
    def __init__(self) -> None:
        self.lines: list[str] = []


def noted(function: Callable[Concatenate[Store, P], R]) -> Callable[Concatenate[Store, P], R]:
    def wrapper(self: Store, *args: P.args, **kwargs: P.kwargs) -> R:
        self.lines.append("before")
        result = function(self, *args, **kwargs)
        self.lines.append("after")
        return result

    return wrapper


@noted
def put(store: Store, key: str, value: int = 0) -> int:
    store.lines.append(f"{key}={value}")
    return len(store.lines)


def main() -> None:
    print(find("users"), find("users", 3), find("users", where="new"), find(limit=2, table="x", where="y"))
    print(find.__name__, Connection.count)
    show("n", 2, "hello")
    show("n", 1, "hello", end="?")
    print(both("b", 1, 5), both("b", 2, 5, c=9), both("b", 1, a=7, b=8))
    store = Store()
    print(put(store, "a"), put(store, "b", 2), put(store, value=3, key="c"))
    print(store.lines)


main()
print(save(1, 2, 3))
