"""Warnings about a caller that nobody can name."""

import warnings


class Base:
    def shown(self) -> None:
        warnings.warn("a", stacklevel=2)

    def plain(self) -> None:
        pass

    @property
    def size(self) -> int:
        warnings.warn("b", stacklevel=2)
        return 1


class Below(Base):
    def shown(self) -> None:
        pass

    def plain(self) -> None:
        warnings.warn("c", stacklevel=2)


def far() -> None:
    warnings.warn("d", stacklevel=3)


def count() -> int:
    return sum(warnings.warn("e", stacklevel=2) or 1 for _ in range(2))


def one(number: int) -> int:
    warnings.warn("f", stacklevel=2)
    return number


@warnings.deprecated("g")
class Old:
    pass


@warnings.deprecated("h")
async def later() -> None:
    pass


warnings.warn("i", stacklevel=2)
print(one(1, 2), one(), one(1, caller="x"))
