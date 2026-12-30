"""Exceptions of a program's own, with arguments, attributes and `__str__`."""


class MyError(Exception):
    pass


class Coded(MyError):
    def __init__(self, code: int, text: str) -> None:
        super().__init__(text)
        self.code = code


class Plain(Exception):
    def __init__(self, a: int, b: str) -> None:
        self.a = a
        self.b = b

    def __str__(self) -> str:
        return f"<{self.a}:{self.b}>"


def f(n: int) -> int:
    if n == 0:
        raise MyError("zero")
    if n == 1:
        raise Coded(42, "one")
    if n == 2:
        raise Plain(7, "two")
    if n == 3:
        raise ValueError
    if n == 4:
        raise ValueError("a", 1, [1.5])
    if n == 5:
        raise KeyError("k")
    if n == 6:
        raise KeyError(1, 2)
    return n * 10


for i in range(9):
    try:
        print(f(i))
    except Coded as e:
        print("coded", e.code, e, repr(e))
    except MyError as e:
        print("mine", e, repr(e))
    except (ValueError, KeyError) as e:
        print("other", str(e), repr(e), type(e).__name__)
    except Exception as e:
        print("any", e, repr(e))
    finally:
        print("next")
try:
    f(2)
except BaseException as e:
    print(isinstance(e, Plain), isinstance(e, MyError))
print("end")
