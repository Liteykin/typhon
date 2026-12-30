"""Arguments by name and by place, where the function wants the other."""


def only(a: int, *, b: int) -> None:
    pass


def place(a: int, /, b: int) -> None:
    pass


only(1, 2)
only(1)
place(a=1, b=2)


class A:
    def go(self, *xs: int) -> None:
        pass

    def on(self, a: int, *, b: int) -> None:
        pass


class B(A):
    def go(self, xs: int) -> None:
        pass

    def on(self, a: int, b: int) -> None:
        pass


pair = [1, 2]
t = (*pair, 1)
u = [*5]
v = {**pair}
w: list[str] = [*pair]
a, *b, c, d = (1, 2)
x, *y = 1, 2, "a"


class C(A):
    def on(self, a: str, *, b: int) -> None:
        pass
