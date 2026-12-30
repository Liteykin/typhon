"""`==` where each side can be a dictionary or an own `Mapping`."""

from collections.abc import Iterator, Mapping, Sequence


class Sizes(Mapping[str, int]):
    def __init__(self, args: Sequence[str]) -> None:
        self.args = args

    def __getitem__(self, key: str) -> int:
        return len(key)

    def __iter__(self) -> Iterator[str]:
        return iter(self.args)

    def __len__(self) -> int:
        return len(self.args)


class Env(Mapping[str, str]):
    def __getitem__(self, key: str) -> str:
        return key

    def __iter__(self) -> Iterator[str]:
        return iter(["home"])

    def __len__(self) -> int:
        return 1


def run(lazy: bool) -> Mapping[str, int]:
    if lazy:
        return Sizes(["home", "user"])
    return {"home": 5, "user": 0}


for lazy in (True, False):
    found = run(lazy)
    print(found == {"home": 5, "user": 0}, found == {"home": 4, "user": 4})
print(len(Env()))


def both(a: Mapping[str, int], b: Mapping[str, int]) -> str:
    return f"{a == b} {a != b} {b == {'home': 4}} {({'home': 4}) == a}"


print(both(Sizes(["home"]), {"home": 4}), both({"home": 4}, Sizes(["home"])), both({"home": 1}, {}))
print(both(Sizes(["home"]), Sizes(["a"])))
