"""`raise` alone raises the `AssertionError` that was just caught."""


def f(x: int) -> None:
    try:
        assert x > 3, x
    except AssertionError as e:
        print("assert", e, repr(e))
    assert x > 1, "text"
    try:
        assert x > 2, "small"
    except AssertionError as e:
        print("assert", e, repr(e))
        raise


f(4)
f(3)
f(2)
