"""What a decorator gets is never closed, right before a class inside of another one."""


def same(kind: type) -> type:
    return kind


class Outer:
    @same(
    class Inner:
        size: int = 1
