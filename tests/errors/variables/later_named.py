"""`:=` where Python doesn't allow it, or where it isn't supported yet."""


def six(xs: list[int]) -> list[int]:
    return [x := x + 1 for x in xs]


def seven(a: int) -> int:
    n := a + 1
    return n


def eight(a: int) -> bool:
    return 0 < a < (b := 10)


key = lambda x: (y := x) + y


def ten(a: int) -> int:
    b = c := a
    return b


print(ten(a := 3))
print(ten(a=b := 3))
