"""Inner functions of methods, with the same names in a class and in one below it."""

from collections.abc import Callable


class A:
    def f(self, x: int) -> int:
        g: Callable[[int, int, int], int] = lambda a, b, c: a + b + c + x

        def helper(a: int, b: str) -> str:
            return b * a

        return g(1, 2, 3) + len(helper(2, "xy"))


class B(A):
    def h[T](self, x: T) -> str:
        g: Callable[[T], str] = lambda a: str(a) + str(x)

        def helper(a: str) -> str:
            return a + "!"

        return helper(g(x))

    def k(self) -> list[int]:
        def helper(a: int) -> int:
            return -a

        return sorted([1, 3, 2], key=helper) + sorted([1, 2, 3], key=lambda n: -n)


print(A().f(1), B().h(2), B().h("a"), B().f(3), B().k())
