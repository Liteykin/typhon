"""An `except ValueError` after a bare `except`."""


def f() -> None:
    try:
        print(1)
    except:
        print(2)
    except ValueError:
        print(3)
    else:
        print(4)
