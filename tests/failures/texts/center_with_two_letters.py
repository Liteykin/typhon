"""`center` wants a single letter to fill up with."""


def f(s: str, by: str) -> str:
    return s.center(9, by)


for by in ["*", "**"]:
    print(f("abc", by))
