"""A descriptor with `__set__` and no `__get__` is what its attribute gives."""


class Loud:
    def __set__(self, thing: object, value: int) -> None:
        print("set", value)


class Room:
    size = Loud()


def change(room: Room, name: str) -> None:
    setattr(room, name, 2)
    print(hasattr(room, name), type(getattr(room, name)).__name__)


room = Room()
room.size = 1
change(room, "size")
