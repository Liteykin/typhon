"""The traceback goes through lambdas, comprehensions and the `key=` of `sorted` and `max`."""


def bad(x: int) -> int:
    if x > 2:
        raise ValueError(x)
    return x


def top(items: list[int]) -> int:
    return max(items, key=lambda x: bad(x))


def run(which: int) -> None:
    if which == 0:
        print(sum(bad(x) for x in [1, 2, 3]))
    elif which == 1:
        print(sorted([3, 1], key=lambda x: -bad(x)))
    elif which == 2:
        print(sorted([3, 1], key=bad))
    elif which == 3:
        print([bad(x) for x in [3]])
    else:
        print(top([1, 5]))


for i in range(5):
    try:
        run(i)
    except ValueError as error:
        if i == 0:
            try:
                raise KeyError("later")
            except KeyError as other:
                print(other)
run(4)
