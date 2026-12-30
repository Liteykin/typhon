"""Methods with `@overload` in another order or with fewer versions than in the class above."""

from typing import overload


class A:
    @overload
    def get(self, key: int) -> str: ...

    @overload
    def get(self, key: str) -> str: ...

    def get(self, key: int | str) -> str:
        return str(key)


class Turned(A):
    @overload
    def get(self, key: str) -> str: ...

    @overload
    def get(self, key: int) -> str: ...

    def get(self, key: int | str) -> str:
        if isinstance(key, int):
            return f"int {key}"
        return f"str {key}"


class Other(A):
    def get(self, key: int | str) -> int | str:
        return key


class Half(A):
    def get(self, key: int) -> str:
        return str(key)


print(Turned().get(1), Other().get(1), Half().get(2))
