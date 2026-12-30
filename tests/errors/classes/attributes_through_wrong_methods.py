"""`__getattr__` and its like get the name of an attribute first."""


class A:
    def __getattr__(self, name: int) -> int:
        return 1

    def __setattr__(self, name: bytes, value: int) -> None:
        print(name)


class B:
    def __getattr__(self) -> int:
        return 1

    def __setattr__(self, name: str) -> None:
        print(name)

    def __delattr__(self, name: str) -> int:
        return 1


a = A()
print(a.x)
a.y = 5
