class Shape:
    def is_round(self) -> bool:
        return False


class Circle(Shape):
    def is_round(self) -> bool:
        return True


def is_round(x: object) -> bool:
    return isinstance(x, Shape) and x.is_round()


print(is_round(Shape()), is_round(Circle()))
