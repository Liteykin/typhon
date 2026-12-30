"""A single new exception from an `except*` goes on without a group."""


def replaces(text: str) -> int:
    number = 0
    try:
        number = int(text)
    except* ValueError as group:
        raise KeyError(f"not {text}") from None
    return number


print(replaces("3"))
print(replaces("x"))
