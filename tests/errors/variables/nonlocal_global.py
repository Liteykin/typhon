"""`nonlocal` for a name that is `global` in the function around it."""

count = 0


def outer() -> None:
    global count

    def inner() -> None:
        nonlocal count
        count += 1

    inner()


outer()
