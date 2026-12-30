"""Tests that always have the same answer, and operators for whole numbers."""


def f(x: float, y: float, n: int, z: bool) -> None:
    print("a" in (1, 2), None in (1, "b"), 1 == "a", 1.5 in [1, 2], b"a" == "a")
    print(~x, x & y, x | n, n << x, n ^ 1.5, ~z, 1 @ 2, "a" - "b", "a" * 1.5, [1] * [2])
    print(+"a", -[1], -z, +z, not x)


f(1.0, 2.0, 3, True)
