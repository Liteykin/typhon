"""What `try` does with functions that always raise."""

from typing import Never


def stop(text: str) -> Never:
    raise ValueError(text)


def g(n: int) -> int:
    try:
        stop("a")
    finally:
        print("finally")


def h() -> int:
    try:
        stop("b")
    except ValueError as e:
        raise KeyError("c") from e
    else:
        print("never")
    return 5


def k(xs: list[int]) -> int:
    for x in xs:
        try:
            stop("d")
        except KeyError:
            print("key")
        except ValueError:
            continue
        finally:
            print("each", x)
    return 1


def m() -> None:
    try:
        try:
            stop("e")
        except* ValueError as group:
            stop("f")
        except* KeyError:
            print("no")
        print("after")
    except ValueError as e:
        print("m", e, type(e.__context__))
    except ExceptionGroup as e:
        print("group", e, e.exceptions)


for f in [lambda: g(1), h, lambda: k([1, 2])]:
    try:
        print(f())
    except (ValueError, KeyError) as e:
        print(type(e), e, e.__cause__)
m()
