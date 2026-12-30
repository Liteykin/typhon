"""`type` and `TypeVar` with too few, too many or unknown types."""

from typing import TypeVar

T = TypeVar("T")
type Json[A] = dict[str, Json[A]] | A
type Pair[A] = tuple[A, A]
Table = dict[str, Undefined]
List2 = list[T]


def f(x: Pair) -> None: ...
def g(x: Pair[int, str]) -> None: ...
def h(x: Json[int]) -> None: ...
def i(x: List2) -> None: ...
def j(x: Pair[Wrong]) -> None: ...


print(Pair)
y: Pair[int] = (1, "a")
z = Table()
