"""A missing key in an `except`, which shows the exception before it."""


def value(known: dict[str, int], name: str) -> int:
    try:
        raise ValueError("first " + name)
    except ValueError as error:
        print(error)
        return known[name]


print(value({"a": 1}, "a"))
print(value({"a": 1}, "b"))
