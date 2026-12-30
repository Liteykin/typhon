"""An empty dictionary for a list, `**` for a list, and an update from an object without items."""


class Prices:
    def keys(self) -> list[str]:
        return ["a", "b"]

    def __getitem__(self, key: str) -> int:
        return len(key)


numbers: list[int] = dict()
names: dict[str, int] = {**[1]}
lengths = {5: 5}
lengths.update(Prices())
