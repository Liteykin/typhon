"""Special methods with another shape than Python's, and `NotImplemented` at other places."""


class A:
    @classmethod
    def __len__(cls) -> int:
        return 1

    @staticmethod
    def __str__() -> str:
        return "a"

    def __exit__(self, kind: object, error: object, trace: object) -> int:
        return 1

    def __bool__(self, x: int) -> bool:
        return True

    def __hash__(self) -> str:
        return "a"

    def go(self) -> int:
        return NotImplemented

    def __add__(self, other: int) -> int | None:
        return NotImplemented

    def __magic__(self) -> int:
        return 1


def f() -> int:
    return NotImplemented
