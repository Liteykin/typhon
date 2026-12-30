"""Decorators of properties that don't work."""


class A:
    @property
    def x(self) -> int:
        return 1

    @x.getter
    def x(self) -> int:
        return 2


class B:
    @property
    def x(self) -> int:
        return 1

    @x.deleter
    def y(self) -> None:
        pass
