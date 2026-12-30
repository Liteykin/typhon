"""The functions that look for an attribute by its name, with too few arguments."""


class Room:
    size = 1


room = Room()
getattr(room)
setattr(room, "size")
hasattr(room)
delattr(room)
