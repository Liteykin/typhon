"""A class of groups that is an `Exception`, with an exit in it."""


class Group(BaseExceptionGroup, ValueError):
    pass


print(repr(Group("fine", [ValueError(1)])))
Group("not fine", [KeyboardInterrupt()])
