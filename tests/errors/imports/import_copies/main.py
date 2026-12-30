"""A file that is imported in a function and copies a value that comes later."""

from settings import change


def copy() -> int:
    from copies import f

    return f()


change(5)
print(copy())
