"""Values that cached_property keeps, found by names that only the running program knows."""

from functools import cached_property


class Maybe:
    def __init__(self) -> None:
        self.plain = 1

    @cached_property
    def value(self) -> int | None:
        print("asked")
        return None


maybe = Maybe()
for name in ["plain", "value", "other"]:
    print(name, getattr(maybe, name, "missing"), hasattr(maybe, name))
for name in ["value", "value"]:
    try:
        delattr(maybe, name)
        print("deleted")
    except AttributeError as error:
        print(error)
