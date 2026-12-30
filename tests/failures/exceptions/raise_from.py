"""`raise ... from e` shows both exceptions."""


class E(Exception):
    pass


def risky(n: int) -> None:
    if n > 2:
        raise E(f"too large: {n}")


def handle(n: int) -> None:
    try:
        risky(n)
    except E as e:
        raise RuntimeError("could not") from e


handle(1)
handle(3)
