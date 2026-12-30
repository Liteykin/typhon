"""singledispatch and singledispatchmethod: the class of the first argument chooses the version."""

from decimal import Decimal
from functools import singledispatch, singledispatchmethod


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size


class Square(Shape):
    pass


@singledispatch
def show(value, depth: int = 0, *, end: str = ".") -> str:
    return f"something {type(value).__name__} {depth}{end}"


@show.register
def _(value: int, depth: int = 0, *, end: str = ".") -> str:
    return f"int {value} {depth}{end}"


@show.register
def _(value: bool, depth: int = 0, *, end: str = ".") -> str:
    return f"bool {value}{end}"


@show.register(str)
def show_text(value: str, depth: int = 0, *, end: str = ".") -> str:
    return f"text {value!r}{end}"


@show.register
def _(value: float | Decimal, depth: int = 0, *, end: str = ".") -> str:
    return f"number {value}{end}"


@show.register
def _(value: Shape, depth: int = 0, *, end: str = ".") -> str:
    return f"shape {value.size}"


@show.register
def _(value: Square, depth: int = 0, *, end: str = ".") -> str:
    return f"square {value.size}" + show(value.size, depth + 1)


everything: list[object] = [1, True, "a", 2.5, None, Shape(3), Square(4), Decimal("1.50"), b"x"]
for one in everything:
    print(show(one), show(one, 2, end="!"))
print(show_text("b"), show.__name__)


class Negator:
    @singledispatchmethod
    def neg(self, arg: object) -> object:
        raise NotImplementedError("Cannot negate a")

    @neg.register
    def _(self, arg: int) -> int:
        return -arg

    @neg.register
    def _(self, arg: bool) -> bool:
        return not arg


class Louder(Negator):
    def neg(self, arg: object) -> object:
        print("neg")
        return super().neg(arg)


for negator in [Negator(), Louder()]:
    print(negator.neg(5), negator.neg(True))
    try:
        negator.neg("a")
    except NotImplementedError as error:
        print(error)
