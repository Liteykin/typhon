"""An item of an object that is only made for it. No call in this program has any arguments."""


class A:
    def __setitem__(self, i: int, value: int) -> None:
        assert i + value == 3


A()[1] = 2
