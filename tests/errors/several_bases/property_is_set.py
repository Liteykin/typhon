"""An attribute of a class that is a property in its base."""


class A:
    @property
    def name(self) -> str:
        return "a"


class B(A):
    def __init__(self) -> None:
        self.name = "b"


print(B().name)
