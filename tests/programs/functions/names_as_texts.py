"""Variables by their names: `locals()`, `globals()` and `vars()`."""

from typing import Callable

limit = 3


def f(a: int, b: str = "x", *rest: int, key: bool = True, **others: int) -> None:
    y = 1
    z = [q for q in range(2)]

    def inner() -> int:
        return y

    print(locals()["a"], locals()["z"], inner())
    for name in ["low", "high"]:
        size = len(name)
        print({key: value for key, value in vars().items() if key in ("name", "size")})


def message(name: str, count: int) -> str:
    total = count * 2
    return "%(name)s: %(count)d of %(total)d" % locals() + " {name}!".format(**locals())


def plain(a: int, b: int) -> None:
    c = a + b
    print(locals())
    if not all(isinstance(value, int) for value in locals().values()):
        print("never")
    print("c" in locals(), "d" in locals(), sorted(locals()))


def more() -> None:
    globals()["limit"] = 5
    print(limit, globals()["limit"])
    globals()["limit"] += 1


f(1)
f(1, "y", 4, key=False, z=5)
print(message("ada", 3))
plain(1, 2)
more()
print(limit, globals()["limit"], locals()["limit"])
globals()["limit"] = 1
print(limit)
print(globals()["message"]("bob", 1))
