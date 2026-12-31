"""What Python calls the type of a function depends on how a program gets to it."""


class Square:
    def area(self) -> float:
        return 4.0

    @staticmethod
    def unit() -> str:
        return "cm"

    @classmethod
    def make(cls) -> str:
        return cls.__name__


class Large(Square):
    def area(self) -> float:
        return 100.0


class Wrong(ValueError):
    pass


def plain() -> str:
    return "plain"


def kind(of: object) -> str:
    return type(of).__name__


print(type(plain).__name__, type(lambda: 1).__name__)
print(type(Square().area).__name__, type(Square().unit).__name__, type(Square().make).__name__)
print(type(Square.area).__name__, type(Square.unit).__name__, type(Square.make).__name__)
print(type(Large().area).__name__, type(Large().unit).__name__, type(Large.make).__name__)
print(kind(plain), kind(Square().area), kind(Square().unit), kind(Square.area), kind(Large.unit), kind(Large.make))
print(kind(Wrong("a")), kind(3))
