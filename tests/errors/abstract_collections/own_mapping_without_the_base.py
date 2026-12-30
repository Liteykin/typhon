"""An own class only counts as a `Mapping` if that is its base."""

from collections.abc import Iterator, Mapping


class Settings:
    def __getitem__(self, key: str) -> int:
        return len(key)

    def __iter__(self) -> Iterator[str]:
        yield "a"

    def __len__(self) -> int:
        return 1


def total(costs: Mapping[str, int]) -> int:
    return sum(costs[name] for name in costs)


print(total(Settings()), total({"a": 1}))
