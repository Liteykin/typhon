"""`+=` puts its result back, so it has to fit."""


class Text:
    def __iadd__(self, other: int) -> str:
        return "a"


class Holder:
    def __init__(self) -> None:
        self.text = Text()
        self._size = 5

    @property
    def size(self) -> int | None:
        return self._size

    @size.setter
    def size(self, value: int) -> None:
        self._size = value


holder = Holder()
holder.text += 5
holder.size += 1
text = Text()
text += 1
print(text)
