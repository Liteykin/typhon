"""A failed `assert` whose text is an f-string."""


def f(s: str, n: int) -> None:
    assert len(s) == n, f"{s!r} has {len(s)}, not {n}"


f("abc", 3)
f("abc", 4)
