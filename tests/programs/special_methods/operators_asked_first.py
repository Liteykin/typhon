"""The right side is asked first if its class is below the one of the left side."""


class A:
    def __add__(self, other: "A") -> str:
        return "A.add"


class B(A):
    def __radd__(self, other: A) -> str:
        return "B.radd"


print(A() + B(), B() + B(), B() + A())


class F:
    def __lt__(self, other: "F") -> bool:
        print("F.lt")
        return True

    def __gt__(self, other: "F") -> bool:
        print("F.gt")
        return False


class G(F):
    def __gt__(self, other: F) -> bool:
        print("G.gt")
        return True


print(F() < G(), G() < F(), F() < F())


class H:
    def __eq__(self, other: object) -> bool:
        print("H.eq")
        return isinstance(other, H)


class I(H):
    def __mul__(self, n: int) -> str:
        return "I*"

    def __rmul__(self, n: int) -> str:
        return "*I"


print(H() == I(), I() * 2, 2 * I())
