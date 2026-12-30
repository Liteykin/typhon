"""What functions with versions for classes don't have yet."""

from functools import singledispatch


@singledispatch
def show(value: object) -> str:
    return "something"


print(show.registry)
