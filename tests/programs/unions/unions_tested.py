"""Tests of values of a union: which `True` it is, code that never runs, names in patterns."""


class D:
    def __init__(self, x: int, b: bool) -> None:
        self.x = x
        self.b = b


class V:
    def __init__(self, x: int) -> None:
        self.x = x


def tested(x: str | bool | float | None, y: bool | int, z: tuple[int, str] | str) -> None:
    match x:
        case True:
            print("yes")
        case False:
            print("no")
        case None:
            print("none")
        case str():
            print("text", x)
        case _:
            print("number", x)
    match y:
        case True:
            print("yes")
        case 0:
            print("zero")
        case 3:
            print("three")
        case _:
            print("other", y)
    match z:
        case "a":
            print("a!")
        case (1, s):
            print("one", s)
        case (n, "b"):
            print("b", n)
        case _:
            print(z)
    if x is True:
        print("is true")
    if y is False or y == 3:
        print("false or three")


def dead() -> None:
    x: int | str = 1
    if isinstance(x, str):
        print(x.upper())
    else:
        print(x + 1)
    if not isinstance(x, int):
        x += "a"
    print(x)
    v: int | D = 3
    match v:
        case D(x=3, b=b):
            print(b)
        case _:
            print("other")
    w: list[int] | int | None = [1]
    if isinstance(w, int):
        print(w + 1)
    elif isinstance(w, list):
        w.append(2)
    print(w)


def taken(t: tuple[int, ...] | dict[str, int] | str) -> None:
    match t:
        case dict() as d:
            d.update({"a": 1})
            print(d)
        case str() as s if len(s) > 1:
            print(s.upper())
        case tuple() as u:
            print(u[0])
        case other:
            print("other", other)
    if isinstance(t, dict) and (e := t):
        e["z"] = 5
        print(e)
    if isinstance(t, str) and not (f := t):
        print("empty", f + "!")


def again(x: int | str) -> None:
    if isinstance(x, int) and (x := "now a text"):
        print(x)
    if isinstance(x, str) and (x := 5) and x:
        print(x)


def classes(v: D | V | int) -> None:
    match v:
        case D(x=3, b=b):
            print("three", b)
        case D(x=x):
            print("D", x)
        case V(x=1):
            print("V1")
        case V():
            print("V")
        case n:
            print(n + 1)


tested(True, True, "a")
tested(False, False, (1, "x"))
tested(None, 3, (2, "b"))
tested("t", 0, (2, "c"))
tested(1.0, 1, "zz")
tested(0.0, 2, "")
dead()
taken((1, 2))
taken({"b": 2})
taken("ab")
taken("a")
taken("")
taken({})
again(5)
again("a")
for v in [D(3, True), D(4, False), V(1), V(2), 5]:
    classes(v)
