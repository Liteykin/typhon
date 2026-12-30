"""`del xs[::0]`."""


def cut(xs: list[int], step: int) -> None:
    del xs[::step]
    print(xs)


for step in [2, 0]:
    cut([1, 2, 3], step)
