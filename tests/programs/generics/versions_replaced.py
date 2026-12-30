"""Methods with `@overload` that classes below replace by one or by other versions."""

from typing import overload


class A:
    @overload
    def get(self, key: int) -> str: ...

    @overload
    def get(self, key: str) -> str: ...

    def get(self, key: int | str) -> str:
        return str(key)

    @overload
    def add(self, x: int, times: int = 2) -> int: ...

    @overload
    def add(self, x: str, times: int = 2) -> str: ...

    def add(self, x: int | str, times: int = 2) -> int | str:
        return x * times

    def both(self) -> str:
        return self.get(1) + self.get("one")


class Plain(A):
    def get(self, key: int | str) -> str:
        return f"Plain {key}"


class Below(Plain):
    def get(self, key: int | str) -> str:
        return "Below " + super().get(key)


class More(A):
    @overload
    def add(self, x: int, times: int = 2) -> int: ...

    @overload
    def add(self, x: str, times: int = 2) -> str: ...

    @overload
    def add(self, x: float, times: int = 2) -> float: ...

    def add(self, x: int | str | float, times: int = 2) -> int | str | float:
        if isinstance(x, str):
            return x + "!" * times
        return x + times


def use(a: A) -> None:
    print(a.get(1), a.get("x"), a.both(), a.add(3), a.add("ab", 3))


for a in [A(), Plain(), Below(), More()]:
    use(a)
print(Plain().get(1), Below().get("x"), More().add(1.5), More().add(1), More().add("a", 1))
