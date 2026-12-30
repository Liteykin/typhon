"""An object can have a `__doc__` of its own, and a class can have an attribute like this for both."""


class Itself:
    """The one of the class."""

    def __init__(self, text: str) -> None:
        self.__doc__ = text


class Named:
    __doc__: str

    def __init__(self, name: str) -> None:
        self.__name__ = name
        self.__doc__ = f"The one of {name}."


one, other = Itself("its own"), Itself("another")
print(Itself.__doc__, one.__doc__, other.__doc__, one.__module__)
other.__doc__ = "changed"
print(Itself.__doc__, one.__doc__, other.__doc__, type(other).__doc__)
named = Named("one")
print(named.__name__, named.__doc__, Named.__name__, named.__class__.__name__, Named.__doc__)
