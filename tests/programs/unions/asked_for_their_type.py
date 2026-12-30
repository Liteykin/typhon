"""`isinstance` for values that can be `None`, a number of two kinds, or a text."""


def ask(number: int | float | None, mixed: str | int | None, data: bytes | None) -> None:
    print(isinstance(number, float), isinstance(number, int), isinstance(mixed, str))
    print(isinstance(data, bytes), isinstance(data, (bytes, int)))


ask(1, "a", None)
ask(2.5, 1, b"")
ask(None, None, None)
