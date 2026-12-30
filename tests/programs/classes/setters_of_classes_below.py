"""A class below can have another setter for the same property."""


class Volume:
    def __init__(self) -> None:
        self._level = 1

    @property
    def level(self) -> int:
        return self._level

    @level.setter
    def level(self, new: int) -> None:
        self._level = new


class Loud(Volume):
    @property
    def level(self) -> int:
        return super().level * 2

    @level.setter
    def level(self, new: int) -> None:
        self._level = new + 1


def turn_up(volume: Volume) -> None:
    volume.level = 5
    volume.level += 1
    print(volume.level)


turn_up(Volume())
turn_up(Loud())
maybe: Volume | None = Loud()
if maybe:
    maybe.level = 3
    print(maybe.level)
