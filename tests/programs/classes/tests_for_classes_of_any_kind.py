"""`isinstance` with a class that a variable holds, with tuples of classes, and with what can be called."""

from typing import Any


class A:
    pass


class B(A):
    def __call__(self) -> int:
        return 1


def check(value: A, of: type[A]) -> bool:
    return isinstance(value, of)


def kind(value: Any) -> str:
    if isinstance(value, bool):
        return "bool"
    if isinstance(value, (int, float)):
        return "number"
    if callable(value):
        return "callable"
    if isinstance(value, (list, tuple, set, dict, str, bytes)):
        return "many"
    if value is None:
        return "nothing"
    return "object"


print(check(A(), B), check(B(), A), check(B(), B))
values: list[Any] = [True, 1, 1.5, B(), [1], (1,), {1}, {1: 2}, "a", b"b", None, A()]
print([kind(value) for value in values])
