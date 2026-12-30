"""Properties without a setter, with a wrong one, and with the wrong type."""


class P:
    @property
    def x(self) -> int:
        return 1

    @x.setter
    def x(self, v: int) -> None:
        pass

    @property
    def y(self) -> int:
        return 1


class Q(P):
    @property
    def x(self) -> int:
        return 2


class R:
    def __init__(self, a: int) -> None:
        self.a = a
        self.b = 3

    @property
    def a(self) -> int:
        return self._a

    @a.setter
    def a(self, v: int) -> None:
        print(self.b)
        self._a = v


class T:
    def __init__(self, a: int) -> None:
        self.a = a

    @property
    def a(self) -> int:
        return self._a

    @a.setter
    def a(self, v: int) -> None:
        if v > 0:
            self._a = v

    @a.setter
    def a(self, v: int, w: int) -> None:
        self._a = v


p = P()
p.x = "a"
p.x += 1.5
p.y = 3
