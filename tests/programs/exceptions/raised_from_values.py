"""`raise` of values that aren't new, and of one that might be `None`."""


def pick(error: Exception | None) -> str:
    try:
        if error is not None:
            raise error
    except (KeyError, ValueError) as caught:
        return f"{type(caught).__name__} {caught}"
    except Exception as caught:
        return f"other {caught!r}"
    return "nothing"


errors: list[Exception | None] = [KeyError("a"), ValueError("b"), OSError("c"), None]
for each in errors:
    print(pick(each))
