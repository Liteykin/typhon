"""Methods that set and forget attributes through `self.__dict__`."""


class Point:
    def __init__(self) -> None:
        self.x, self.y = 1, 2

    def __setattr__(self, name: str, value: int) -> None:
        self.__dict__[name] = value + 1

    def forget(self) -> None:
        del self.__dict__["x"]


point = Point()
point.x = 7
print(point.__dict__)
point.forget()
print(point.__dict__, hasattr(point, "x"))
