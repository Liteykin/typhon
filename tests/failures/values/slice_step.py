"""A kept `slice` with a step of zero."""


def cut(xs: list[int], by: slice) -> list[int]:
    return xs[by]


for step in [2, -1, 0]:
    print(cut([1, 2, 3], slice(None, None, step)))
