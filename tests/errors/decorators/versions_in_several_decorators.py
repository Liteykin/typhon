"""A function that is a version for two classes, and one of what has no versions."""

from functools import singledispatch


@singledispatch
def show(x: object) -> str:
    return "object"


@show.register
@show.register(int)
def show_text(x: str) -> str:
    return "text"
