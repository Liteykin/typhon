"""A type parameter that only gets `None` stands for something that can be `None`."""


class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value


def same[T](x: T) -> T:
    return x


def pair[T](a: T, b: T) -> list[T]:
    return [a, b]


b: Box[int | None] = Box(None)
print(b.value, same(None), pair(None, None), pair(None, "x"), pair(1.5, None))
c: Box[int | None] = Box(None)
c.value = 5
print(c.value)
