"""Functions that delete their variables."""


def shift(xs, n):
    first = xs[0]
    for i in range(n):
        last = xs.pop()
        xs.insert(0, last)
        del last
    del i
    return first


print(shift([1, 2, 3], 2))
