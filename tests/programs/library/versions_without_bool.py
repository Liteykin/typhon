"""singledispatch with a version for `int` and none for `bool`, as in Python's own documentation."""

from functools import singledispatch


@singledispatch
def fun(arg, verbose: bool = False) -> str:
    return f"{'Let me just say, ' if verbose else ''}{arg}"


@fun.register
def _(arg: int, verbose: bool = False) -> str:
    return f"{'Strength in numbers, eh? ' if verbose else ''}{arg}"


@fun.register
def _(arg: str, verbose: bool = False) -> str:
    return arg.upper()


print(fun("Hello, world."), fun(42, verbose=True), fun(1.5, verbose=True), fun(7), fun(None))
