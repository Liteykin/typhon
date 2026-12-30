"""`__class__` in a method is the class that it is written in, and `self.__class__` the one of the object."""


class Shape:
    corners = 0
    made: list[str] = []

    def __init__(self) -> None:
        __class__.made.append(self.__class__.__name__)

    def about(self) -> str:
        def inner() -> str:
            return __class__.__qualname__

        return f"{__class__.__name__} {inner()} {self.__class__.__name__} {__class__.corners} {self.corners}"

    def is_plain(self) -> bool:
        return self.__class__ is __class__

    def again(self) -> "Shape":
        return __class__()

    @staticmethod
    def count() -> int:
        return len(__class__.made)


class Square(Shape):
    corners = 4

    def about(self) -> str:
        return super().about() + f" / {__class__.__name__} {__class__.corners}"


class Small(Square):
    pass


class Outer:
    class Inner:
        def about(self) -> str:
            return f"{__class__} {__class__.__name__} {isinstance(self, __class__)}"


for shape in [Shape(), Square(), Small()]:
    print(shape.about(), shape.is_plain(), type(shape.again()).__name__)
print(Shape.made, Small.count(), Outer.Inner().about())
