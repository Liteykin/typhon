"""`next(x, default)` for objects with `__next__` and for files, and other exceptions than the last one."""

from io import StringIO


class Count:
    def __init__(self, n: int) -> None:
        self.n = n

    def __iter__(self) -> "Count":
        return self

    def __next__(self) -> int:
        if self.n <= 0:
            raise StopIteration
        self.n -= 1
        if self.n == 7:
            raise ValueError("seven")
        return self.n


class Down(Count):
    def __next__(self) -> int:
        value = super().__next__()
        return value * 10


def go(c: Count) -> int:
    total = 0
    while True:
        try:
            value = next(c, None)
        except ValueError as e:
            print(e)
            continue
        if value is None:
            break
        total += value
    return total


print(next(Count(3), -1), next(Count(0), -1))
c = Count(2)
print(next(c, 5), next(c, 5), next(c, 5), next(c, 5))
print(go(Count(12)), go(Down(10)))
s = StringIO("a,b\n1,2\n")
header = next(s, "")
print(header.strip().split(","), next(s, "none"), next(s, "none"), repr(next(s, "")))
print([ch for ch in next(StringIO("xyz"), "")])
try:
    print(next(Count(0)))
except StopIteration:
    print("stopped")
