"""Values of unions next to numbers of other kinds: 1 == True == 1.0, but only exactly."""


def u(x: str | bool | float | None) -> str | bool | float | None:
    return x


def m(x: int | str) -> int | str:
    return x


vs: list[str | bool | float | None] = [0.0, 1.0, -0.0, True, False, "a", "", None, 0.5, "False"]
for v in vs:
    w = u(v)
    print(
        w == False,
        w == True,
        False == w,
        w != False,
        w == 0.0,
        w == 1,
        w == 0,
        w is None,
        w in [False],
        w in (0.0, "a"),
    )
js: list[int | str] = [0, 1, "0", 2]
for i in js:
    j = m(i)
    print(j == False, j == True, True == j, j == 1.0, j == 0.0, j != 2.0, j in [1.0], j in {True})


def number(x: int | float | str) -> int | float | str:
    return x


whole, broken, truths = [1, 2, 2**62, -(2**63)], [1.0, 2.5, 9007199254740992.0, 2.0**63], [True, False]
for n in [number(1), number(1.0), number(2.5), number(2**53 + 1), number(2**53), number(2.0**62), number("1")]:
    print(n in whole, n in broken, n in truths, n in {1, 5}, n in {1.0: 2, 9007199254740992.0: 3}, n not in broken)
for f in [number(-(2.0**63)), number(2.0**63), number(1e300), number(-1e300), number(1e300 * 1e10), number(2**63 - 1)]:
    print(f in whole, f in {-(2**63): 1}, f in [True], f in (1, 2.5), f == 2**63, f in broken)
nan = number(float("nan"))
print(nan in whole, nan in {1: 2}, nan in truths, nan == 1)
print(
    number(256) in truths, number(257) in {True}, number(256.0) in {True: 1}, number(-1) in truths, number(0) in [True]
)
