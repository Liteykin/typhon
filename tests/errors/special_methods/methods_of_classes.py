"""Methods of classes and conversions that are defined or used in a wrong way."""

class Base:
    def __init_subclass__(cls, /, size: int) -> None:
        print(size)


class A(Base):
    pass


class B(Base, size="big"):
    pass


class C(Base, size=1, colour="red"):
    pass


class D:
    pass


class F:
    def __class_getitem__(cls) -> int:
        return 1

    def __index__(self) -> str:
        return "1"

    def __length_hint__(self) -> float:
        return 1.0

    def __bytes__(self) -> str:
        return ""


class G:
    def __init_subclass__(cls, size: int, /) -> None:
        print(size)


class H:
    pass


print(H[1])
