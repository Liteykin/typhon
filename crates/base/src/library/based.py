# What a class has whose base is a built-in type: one of that type as its only attribute, which
# stands for the object wherever the class has nothing of its own. The methods in here are for
# `super()`, and for what only sees the object, such as a list with some of them.
from typing import Iterable, Iterator, Self

def Same[A, B](value: A) -> B: ...

class _list[T]:
    def __init__(self, items: Iterable[T] = (), /) -> None:
        self.__items__: list[T] = list(items)

    def __based_on(self) -> list[T]:
        return self.__items__

    def __repr__(self) -> str:
        return repr(self.__items__)

    def __eq__(self, other: _list[T]) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _list[T]) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _list[T]) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _list[T]) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _list[T]) -> bool:
        return self.__items__ >= other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: T, /) -> bool:
        return item in self.__items__

    def __iter__(self) -> Iterator[T]:
        yield from self.__items__

    def __reversed__(self) -> Iterator[T]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: int, /) -> T:
        return self.__items__[index]

    def __setitem__(self, index: int, value: T, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: int, /) -> None:
        del self.__items__[index]

    def __add__(self, other: list[T], /) -> list[T]:
        return self.__items__ + other

    def __mul__(self, other: int, /) -> list[T]:
        return self.__items__ * other

    def __rmul__(self, other: int, /) -> list[T]:
        return other * self.__items__

    def __iadd__(self, other: Iterable[T], /) -> Self:
        self.__items__ += other
        return self

    def __imul__(self, other: int, /) -> Self:
        self.__items__ *= other
        return self

class _set[T]:
    def __init__(self, items: Iterable[T] = (), /) -> None:
        self.__items__: set[T] = set(items)

    def __based_on(self) -> set[T]:
        return self.__items__

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.__items__ if self.__items__ else ''})"

    def __eq__(self, other: _set[T]) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _set[T]) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _set[T]) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _set[T]) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _set[T]) -> bool:
        return self.__items__ >= other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: T, /) -> bool:
        return item in self.__items__

    def __iter__(self) -> Iterator[T]:
        yield from self.__items__

    def _kept_iter(self) -> Iterator[T]:
        return iter(self.__items__)

    def __ior__(self, other: set[T], /) -> Self:
        self.__items__ |= other
        return self

    def __iand__(self, other: set[T], /) -> Self:
        self.__items__ &= other
        return self

    def __isub__(self, other: set[T], /) -> Self:
        self.__items__ -= other
        return self

    def __ixor__(self, other: set[T], /) -> Self:
        self.__items__ ^= other
        return self

class _dict[K, V]:
    def __init__(self, items: Iterable[tuple[K, V]] = (), /) -> None:
        self.__items__: dict[K, V] = dict(items)

    def __init__(self, items: dict[K, V], /) -> None:
        self.__items__: dict[K, V] = dict(items)

    def __init__(self, /, **others: V) -> None:
        self.__items__: dict[K, V] = Same(others)

    def __init__(self, items: dict[K, V], /, **others: V) -> None:
        self.__items__: dict[K, V] = dict(items)
        more: dict[K, V] = Same(others)
        self.__items__.update(more)

    def __init__(self, items: Iterable[tuple[K, V]], /, **others: V) -> None:
        self.__items__: dict[K, V] = dict(items)
        more: dict[K, V] = Same(others)
        self.__items__.update(more)

    def __based_on(self) -> dict[K, V]:
        return self.__items__

    def __repr__(self) -> str:
        return repr(self.__items__)

    def __eq__(self, other: _dict[K, V]) -> bool:
        return self.__items__ == other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: K, /) -> bool:
        return item in self.__items__

    def _kept(self) -> dict[K, V]:
        return self.__items__

    def _kept_iter(self) -> Iterator[K]:
        return iter(self.__items__)

    def __iter__(self) -> Iterator[K]:
        yield from self.__items__

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: K, /) -> V:
        if index in self.__items__:
            return self.__items__[index]
        return self.__missing__(index)

    def __missing__(self, key: K, /) -> V:
        raise KeyError(key)

    def __setitem__(self, index: K, value: V, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: K, /) -> None:
        del self.__items__[index]

    def __or__(self, other: dict[K, V], /) -> dict[K, V]:
        return self.__items__ | other

    def __ror__(self, other: dict[K, V], /) -> dict[K, V]:
        return other | self.__items__

    def __ior__(self, other: dict[K, V], /) -> Self:
        self.__items__ |= other
        return self

class _str:
    def __init__(self, value: str = "", /) -> None:
        self.__items__ = value

    def __init__(self, value: object, /) -> None:
        self.__items__ = str(value)

    def __based_on(self) -> str:
        return self.__items__

    def __str__(self) -> str:
        return str(self.__items__)

    def __repr__(self) -> str:
        return repr(self.__items__)

    def __hash__(self) -> int:
        return hash(self.__items__)

    def __eq__(self, other: _str) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _str) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _str) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _str) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _str) -> bool:
        return self.__items__ >= other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: str, /) -> bool:
        return item in self.__items__

    def __iter__(self) -> Iterator[str]:
        yield from self.__items__

    def __getitem__(self, index: int, /) -> str:
        return self.__items__[index]

    def __add__(self, other: str, /) -> str:
        return self.__items__ + other

    def __mul__(self, other: int, /) -> str:
        return self.__items__ * other

    def __rmul__(self, other: int, /) -> str:
        return other * self.__items__

class _int:
    def __init__(self, value: int = 0, /) -> None:
        self.__items__ = value

    def __init__(self, value: float, /) -> None:
        self.__items__ = int(value)

    def __init__(self, value: str, /, base: int = 10) -> None:
        self.__items__ = int(value, base)

    def __based_on(self) -> int:
        return self.__items__

    def __repr__(self) -> str:
        return repr(self.__items__)

    def __hash__(self) -> int:
        return hash(self.__items__)

    def __eq__(self, other: _int) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _int) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _int) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _int) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _int) -> bool:
        return self.__items__ >= other.__items__

    def __add__(self, other: int, /) -> int:
        return self.__items__ + other

    def __sub__(self, other: int, /) -> int:
        return self.__items__ - other

    def __mul__(self, other: int, /) -> int:
        return self.__items__ * other

    def __floordiv__(self, other: int, /) -> int:
        return self.__items__ // other

    def __mod__(self, other: int, /) -> int:
        return self.__items__ % other

    def __and__(self, other: int, /) -> int:
        return self.__items__ & other

    def __or__(self, other: int, /) -> int:
        return self.__items__ | other

    def __xor__(self, other: int, /) -> int:
        return self.__items__ ^ other

    def __truediv__(self, other: int, /) -> float:
        return self.__items__ / other

    def __radd__(self, other: int, /) -> int:
        return other + self.__items__

    def __rsub__(self, other: int, /) -> int:
        return other - self.__items__

    def __rmul__(self, other: int, /) -> int:
        return other * self.__items__

    def __rfloordiv__(self, other: int, /) -> int:
        return other // self.__items__

    def __rmod__(self, other: int, /) -> int:
        return other % self.__items__

    def __neg__(self) -> int:
        return -self.__items__

    def __abs__(self) -> int:
        return abs(self.__items__)

    def __int__(self) -> int:
        return self.__items__

    def __bool__(self) -> bool:
        return self.__items__ != 0

class _float:
    def __init__(self, value: float = 0.0, /) -> None:
        self.__items__ = value

    def __init__(self, value: int, /) -> None:
        self.__items__ = float(value)

    def __init__(self, value: str, /) -> None:
        self.__items__ = float(value)

    def __based_on(self) -> float:
        return self.__items__

    def __repr__(self) -> str:
        return repr(self.__items__)

    def __hash__(self) -> int:
        return hash(self.__items__)

    def __eq__(self, other: _float) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _float) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _float) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _float) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _float) -> bool:
        return self.__items__ >= other.__items__

    def __add__(self, other: float, /) -> float:
        return self.__items__ + other

    def __sub__(self, other: float, /) -> float:
        return self.__items__ - other

    def __mul__(self, other: float, /) -> float:
        return self.__items__ * other

    def __truediv__(self, other: float, /) -> float:
        return self.__items__ / other

    def __floordiv__(self, other: float, /) -> float:
        return self.__items__ // other

    def __mod__(self, other: float, /) -> float:
        return self.__items__ % other

    def __radd__(self, other: float, /) -> float:
        return other + self.__items__

    def __rsub__(self, other: float, /) -> float:
        return other - self.__items__

    def __rmul__(self, other: float, /) -> float:
        return other * self.__items__

    def __rtruediv__(self, other: float, /) -> float:
        return other / self.__items__

    def __rfloordiv__(self, other: float, /) -> float:
        return other // self.__items__

    def __rmod__(self, other: float, /) -> float:
        return other % self.__items__

    def __neg__(self) -> float:
        return -self.__items__

    def __abs__(self) -> float:
        return abs(self.__items__)

    def __float__(self) -> float:
        return self.__items__

    def __bool__(self) -> bool:
        return self.__items__ != 0.0
