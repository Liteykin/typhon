"""An untyped descriptor whose value is `None` for a while."""


class Box:
    def __init__(self, inner):
        self.inner = inner

    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        return obj.__dict__[self.name]

    def __set_name__(self, owner, name):
        self.name = name

    def __set__(self, obj, value):
        obj.__dict__[self.name] = value


class Thing:
    size = Box(None)

    def __init__(self, size):
        self.size = size


thing = Thing(None)
print(Thing.size.name, Thing.size.inner)
print(thing.size)
thing.size = "text"
print(thing.size.upper())
thing.size = None
print(thing.size.upper())
