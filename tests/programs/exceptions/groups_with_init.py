"""Groups with an `__init__` of their own."""
import sys
from collections.abc import Sequence

n = len(sys.argv)


class B(ExceptionGroup):
    def __init__(self, message: str, excs: Sequence[Exception]) -> None:
        print("in", self.message, self.exceptions)
        super().__init__("changed", [KeyError(2)])
        self.code = n


b = B("b", [ValueError(1)])
print(b, b.message, b.exceptions, repr(b), b.code)


class C(ExceptionGroup):
    def __init__(self, message: str, excs: Sequence[Exception]) -> None:
        super().__init__(message)


c = C("b", (ValueError(n),))
print(c, repr(c))


class D(ExceptionGroup):
    def __init__(self, message: str, excs: Sequence[Exception]) -> None:
        super().__init__()


d = D("b", (ValueError(1),))
print(d, repr(d))


class E(ExceptionGroup):
    label = "none"

    def __init__(self, message: str, excs: list[Exception], extra: int = 3) -> None:
        message = message.upper()
        excs = []
        self.extra = extra

    def __str__(self) -> str:
        return f"{self.message}/{self.extra}"


e = E("b", [ValueError(1)])
print(e, repr(e), len(e.exceptions))


class F(E):
    def __init__(self, message: str, excs: list[Exception]) -> None:
        super().__init__("other", [KeyError()], 9)


f = F("f", [ValueError(1), OSError("no")])
print(f, repr(f), len(f.exceptions), f.split(OSError))


class Mixin:
    name = "mixin"

    def __init__(self) -> None:
        self.seen: list[str] = []

    def hello(self) -> str:
        return f"hello {self.name} {self.seen}"


class G(Mixin, ExceptionGroup):
    def __init__(self, message: str, excs: Sequence[Exception]) -> None:
        Mixin.__init__(self)
        self.seen.append(message)


class H(ExceptionGroup, Mixin):
    def __init__(self, message: str, excs: Sequence[Exception]) -> None:
        Mixin.__init__(self)
        self.seen.append(message)


try:
    raise G("g", [ValueError(1), H("h", [KeyError("k")])])
except* KeyError as group:
    print(repr(group))
    for x in group.exceptions:
        print(repr(x))
except* ValueError as group:
    print(repr(group), type(group).__name__)
for one in (G("g", [ValueError(1)]), H("g", [ValueError(1)])):
    print(one.hello(), one, isinstance(one, Mixin))


class X(BaseExceptionGroup):
    def __init__(self, message: str, errors: Sequence[BaseException]) -> None:
        super().__init__(message, errors)
        self.count = len(errors)

    def derive(self, excs: Sequence[BaseException]) -> "X":
        return X(self.message, excs)


x = X("x", [KeyboardInterrupt(), ValueError(2)])
print(repr(x), x.count, x.split(KeyboardInterrupt), x.subgroup(TypeError))


def make(errors: Sequence[Exception]) -> ExceptionGroup:
    return ExceptionGroup("made", errors)


print(repr(make([ValueError()])))


def make_both(errors: Sequence[Exception]) -> ExceptionGroup:
    return ExceptionGroup("made", errors)


print(make_both([ValueError()]), make_both((ValueError(),)))
none: list[Exception] = []
try:
    ExceptionGroup("x", none)
except ValueError as error:
    print(error)
