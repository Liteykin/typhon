"""`**kwargs` that is replaced, tested or handed on."""


def replaced(**kwargs: int) -> dict[str, int]:
    kwargs = {"a": 1}
    return kwargs


def count(*args: int, **kwargs: int) -> int:
    return len(args) + len(kwargs)


def passed(*args: int, **kwargs: int) -> int:
    if "a" in kwargs or not args:
        return -1
    for arg in args:
        print(arg)
    return count(*args, **kwargs)


def named(self: int, x: int) -> int:
    return self + x


def outer() -> int:
    size = 5

    def inner(inner: int) -> int:
        return inner + size

    return inner(1)


print(replaced(b=1), passed(1, b=2), passed(1, a=2), passed(b=1), named(1, 2), outer())
