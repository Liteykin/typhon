"""`isinstance` with a protocol, where the answer isn't the same as fitting."""

from typing import Protocol, runtime_checkable


@runtime_checkable
class Taking(Protocol):
    def __getitem__(self, key: int) -> int: ...


@runtime_checkable
class Going(Protocol):
    def go(self) -> int: ...


class A:
    def go(self, by: int) -> int:
        return by


def f(a: A | int, xs: list[int] | set[int], t: tuple[int, int] | str, none: A | None) -> None:
    print(isinstance(a, Going), isinstance(xs, Taking), isinstance(t, Taking), isinstance(none, Going))
