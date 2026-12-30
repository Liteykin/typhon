"""`raise` with something that is one of two exceptions."""


def pick(first: bool) -> ValueError | KeyError:
    return ValueError("a") if first else KeyError("b")


def describe(first: bool) -> str:
    try:
        raise pick(first)
    except ValueError as error:
        return f"value {error}"
    except KeyError as error:
        return f"key {error}"


print(describe(True), describe(False))
