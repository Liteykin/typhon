"""`type` of what has none here, and a `start` that would be computed too early."""


class Box:
    def size(self) -> int:
        return 1


def show(xs: list[int], box: Box) -> None:
    print(type(len), type(Box), type(show))
    print(list(enumerate((x for x in xs), box.size())), list(enumerate((x for x in xs), (y := 5))))


show([1], Box())
get = getattr
has = hasattr
