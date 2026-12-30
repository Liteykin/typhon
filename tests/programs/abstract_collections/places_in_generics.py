"""Places for several kinds in generic functions, in classes and in methods that replace each other."""

from abc import ABC, abstractmethod
from collections.abc import Iterator, Mapping, Sequence


class Env(Mapping[str, str]):
    def __init__(self, **values: str) -> None:
        self.values_ = values

    def __getitem__(self, key: str) -> str:
        return self.values_[key]

    def __iter__(self) -> Iterator[str]:
        yield from self.values_

    def __len__(self) -> int:
        return len(self.values_)


def largest[T](xs: Sequence[T]) -> T:
    return xs[-1]


def inverted[K, V](given: Mapping[K, V]) -> dict[V, K]:
    return {value: key for key, value in given.items()}


class Row[T](Sequence[T]):
    def __init__(self, *items: T) -> None:
        self.items = items

    def __getitem__(self, at: int) -> T:
        return self.items[at]

    def __len__(self) -> int:
        return len(self.items)


print(largest([1, 2]), largest("ab"), largest((1.5, 2.5)), largest(Row("x", "y")), largest(Row(1, 2)))
print(inverted({"a": 1}), inverted(Env(home="/root", user="me")))


class Tool(ABC):
    @abstractmethod
    def run(self, args: Sequence[str], env: Mapping[str, str]) -> Mapping[str, int]: ...


class Count(Tool):
    def run(self, args: Sequence[str], env: Mapping[str, str]) -> Mapping[str, int]:
        return {arg: len(env.get(arg, "")) for arg in args}


class Sizes(Mapping[str, int]):
    def __init__(self, args: Sequence[str]) -> None:
        self.args = args

    def __getitem__(self, key: str) -> int:
        if key not in self.args:
            raise KeyError(key)
        return len(key)

    def __iter__(self) -> Iterator[str]:
        return iter(self.args)

    def __len__(self) -> int:
        return len(self.args)


class Lazy(Tool):
    def run(self, args: Sequence[str], env: Mapping[str, str]) -> Mapping[str, int]:
        return Sizes(args)


tools: list[Tool] = [Count(), Lazy()]
for tool in tools:
    found = tool.run(["home", "user"], Env(home="/root"))
    print(dict(found), found["home"], isinstance(found, Mapping), isinstance(found, dict), found == {"home": 5, "user": 0})
    found = tool.run(("home",), {"home": "/x"})
    print(sorted(found.items()))
