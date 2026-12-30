"""`a, b = map(...)` with four items stops at the third."""


def show(text: str) -> int:
    print(text)
    return int(text)


a, b = map(show, ["1", "2"])
print(a, b)
a, b = map(show, ["1", "2", "3", "4"])
