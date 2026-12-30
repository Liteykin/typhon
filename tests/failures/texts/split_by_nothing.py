"""`split` with an empty text."""


def f(s: str, by: str) -> list[str]:
    return s.split(by)


for by in [",", ""]:
    print(f("a,b", by))
