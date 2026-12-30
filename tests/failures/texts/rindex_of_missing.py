"""`rindex` of a letter that isn't in the text."""


def f(s: str, p: str) -> int:
    return s.rindex(p) + s.index(p, 1)


print(f("abab", "b"))
print(f("abab", "c"))
