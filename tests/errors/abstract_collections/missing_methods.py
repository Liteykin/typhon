"""A class based on `Mapping` or `Sequence` has to write some of the methods itself."""

from collections.abc import Mapping, Sequence


class Settings(Mapping[str, int]):
    def __getitem__(self, key: str) -> int:
        return len(key)


class Deck(Sequence[int]):
    def __getitem__(self, at: int) -> str:
        return str(at)

    def __len__(self) -> int:
        return 3


print(Settings()["a"])
print(Deck()[0])
