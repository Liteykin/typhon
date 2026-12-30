"""A loop over the first length of a list that gets shorter."""


def shorten(xs: list[int]) -> int:
    return xs.pop()


xs = [1, 2, 3]
for i in range(len(xs)):
    print(xs[i], shorten(xs))
