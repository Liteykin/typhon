"""`__round__`, `__floor__`, `__ceil__`, `__trunc__` and `__divmod__`."""

import math


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __round__(self, ndigits: int | None = None) -> "Money":
        return Money(round(self.cents / 100) * 100 if ndigits is None else self.cents)

    def __floor__(self) -> int:
        return self.cents // 100

    def __ceil__(self) -> int:
        return -(-self.cents // 100)

    def __trunc__(self) -> int:
        return int(self.cents / 100)

    def __divmod__(self, other: int) -> tuple[int, int]:
        return divmod(self.cents, other)

    def __repr__(self) -> str:
        return f"Money({self.cents})"


class Exact:
    def __round__(self) -> int:
        return 7


m = Money(-1234)
print(round(m), round(m, 1), math.floor(m), math.ceil(m), math.trunc(m), divmod(m, 100), round(Exact()) + 1)
print(math.floor(2.5), math.ceil(2.5), math.trunc(-2.5), divmod(7, 2), round(2.5), round(2.567, 2))
