"""An index right after the last item."""


def last(xs: list[int], i: int) -> int:
    print("looking")
    return xs[i]


for i in [-3, 3]:
    print(last([1, 2, 3], i))
