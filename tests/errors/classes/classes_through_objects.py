"""A class inside of another one is reached through that class, and functions can't take classes of any type."""


class Room:
    class Door:
        width = 1

    size = 2


def make[T](kind: type[T]) -> T:
    return kind()


def rented() -> Room:
    return Room()


rented().Door()
print(Room.Door().width, Room().Door().width, make(Room).size)
