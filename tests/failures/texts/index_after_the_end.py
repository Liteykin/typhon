"""A letter after the last one of a text."""


def f(s: str, i: int) -> str:
    return s[i]


for i in [1, -3, 3]:
    print(f("abc", i))
