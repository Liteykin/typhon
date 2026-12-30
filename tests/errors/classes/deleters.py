"""Properties that somebody deletes or sets in a wrong way."""


class A:
    @property
    def x(self) -> int:
        return 1

    @property
    def y(self) -> int:
        return 1

    @y.deleter
    def y(self, more: int) -> None:
        pass

    @property
    def z(self) -> int:
        return 1

    @z.deleter
    def z(self) -> int:
        return 5

    @property
    def w(self) -> int:
        return 1

    @w.deleter
    def w(self) -> None:
        pass


class B(A):
    @property
    def w(self) -> int:
        return 2


a = A()
del a.x
a.w = 5
del a.w


class P:
    def _get(self) -> int:
        return 1

    def _set(self, value: int) -> None:
        pass

    x = property(_get, _set)
    y = property(_get)


p = P()
p.x = "text"
p.y = 5
del p.x
del p.y
print(P.x, p.x.nope, p.z)
b: str = p.x
