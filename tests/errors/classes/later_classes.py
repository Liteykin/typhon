"""An `__iter__` that returns a list, and a class below `bytes`."""


class A:
    def __iter__(self) -> list[int]:
        return [1]


class B:
    pass


class N(bytes):
    pass


for x in A():
    print(x)
