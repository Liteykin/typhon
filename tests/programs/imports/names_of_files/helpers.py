"""Some
    helpers.
"""


class Tool:
    """Does something."""

    class Part:
        pass

    def use(self) -> str:
        return f"{__name__} {self.__module__} {__class__.__module__}"


class Broken(Exception):
    """It broke."""


def make() -> Tool:
    """Makes one."""
    return Tool()


def names() -> str:
    return f"{__name__} {make.__module__} {make().use()} {__doc__!r}"


def fail(number: int) -> None:
    raise Broken(number)
