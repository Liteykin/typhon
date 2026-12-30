"""`SupportsInt` and the others, as types and in `isinstance`."""

from typing import SupportsAbs, SupportsBytes, SupportsComplex, SupportsFloat, SupportsIndex, SupportsInt, SupportsRound


class Weight:
    def __init__(self, value: float) -> None:
        self.value = value

    def __int__(self) -> int:
        return int(self.value)

    def __float__(self) -> float:
        return self.value

    def __complex__(self) -> complex:
        return complex(self.value, 1)

    def __bytes__(self) -> bytes:
        return str(self.value).encode()

    def __index__(self) -> int:
        return round(self.value)

    def __abs__(self) -> "Weight":
        return Weight(abs(self.value))

    def __round__(self, digits: int = 0) -> "Weight":
        return Weight(round(self.value, digits))

    def __repr__(self) -> str:
        return f"Weight({self.value})"


def whole(x: SupportsInt) -> int:
    return int(x)


def real(x: SupportsFloat) -> float:
    return float(x)


def both(x: SupportsComplex) -> complex:
    return complex(x)


def raw(x: SupportsBytes) -> bytes:
    return bytes(x)


def pick(xs: list[str], at: SupportsIndex) -> str:
    return xs[at]


def size[T](x: SupportsAbs[T]) -> T:
    return abs(x)


w = Weight(-2.75)
print(whole(w), whole(3.9), whole(True), real(w), real(2), both(w), raw(w), pick(["a", "b", "c", "d"], Weight(2.2)), pick(["a", "b"], 1))
print(size(w), size(-3), size(-2.5))
for x in (w, 1, 2.5, "a", b"a", 1j, True, [1]):
    print(isinstance(x, SupportsInt), isinstance(x, SupportsFloat), isinstance(x, SupportsComplex), isinstance(x, SupportsBytes), isinstance(x, SupportsIndex), isinstance(x, SupportsAbs), isinstance(x, SupportsRound))
