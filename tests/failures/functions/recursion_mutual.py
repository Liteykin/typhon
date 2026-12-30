"""Two functions that call each other without an end."""


def ping(n: int) -> int:
    return pong(n + 1) + 1 if n >= 0 else 0


def pong(n: int) -> int:
    return ping(n + 1) + 1


print(ping(0))
