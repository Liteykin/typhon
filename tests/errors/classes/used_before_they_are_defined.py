"""Classes as values above the line that defines them."""


def show() -> None:
    print(Point().x)


print(Point)
show()


class Point:
    x = 1
