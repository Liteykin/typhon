"""A function that can end without a result, and names that are read before they are set."""


def label(n: int) -> int:
    if n > 3:
        return 1


def size() -> float:
    return ratio() * WIDTH


print(size())


def ratio() -> float:
    return 0.5


print(size())
WIDTH = 3
for i in range(WIDTH):
    y = i
print(y)
