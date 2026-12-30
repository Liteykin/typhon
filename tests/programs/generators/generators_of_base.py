import sys
from collections.abc import Iterator


class A:
    def __init__(self) -> None:
        self.all = self.numbers()

    def numbers(self) -> Iterator[int]:
        try:
            yield 1
            yield 2
            yield 3
        finally:
            print("over")

    def items(self) -> Iterator[int]:
        return self.all


class B(A):
    def items(self) -> Iterator[int]:
        for x in super().items():
            print("first", x)
            if x == len(sys.argv):
                break
        yield 5
        yield next(self.all)


b = B()
for x in b.items():
    print(x)
print(list(b.all))
