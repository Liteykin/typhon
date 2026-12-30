"""`except ValueError, TypeError as e` without brackets."""


def f() -> None:
    try:
        print(1)
    except ValueError, TypeError as e:
        print(e)
