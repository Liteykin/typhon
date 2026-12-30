"""A class that says itself what its description and its module are."""


class Room:
    __doc__ = "A place to be."
    __module__ = "house"


class Hall(Room):
    """A larger one."""


class Error(Exception):
    __module__ = "house"


print(Room.__doc__, Room.__module__, Room().__doc__, Room().__module__)
print(Hall.__doc__, Hall.__module__, Hall().__module__)
print(Error.__module__, Error("a").__module__)
