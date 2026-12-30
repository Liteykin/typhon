"""What comes after a call that never returns isn't reached, but must still make sense."""


def fail(n: int) -> int:
    assert False, "always"


if 8:
    print(5, fail(3))
