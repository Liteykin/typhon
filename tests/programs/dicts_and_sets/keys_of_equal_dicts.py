"""Two dictionaries are compared by looking up each key once, which asks the key that is already there."""


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        print("asked", self.name)
        return isinstance(other, Loud)

    def __hash__(self) -> int:
        return 1


class Always:
    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return 1


def compare(a: dict[Loud, int], b: dict[Loud, int]) -> None:
    print(a == b, a != b)


def compare_mixed(a: Loud | Always, b: Loud | Always) -> None:
    print({a: 1} == {b: 1}, {b: 1} == {a: 1}, {a} == {b}, {b} == {a})


def compare_deep(a: dict[str, dict[int, list[int]]], b: dict[str, dict[int, list[int]]]) -> None:
    print(a == b, b == a, a != b)


compare({Loud("left"): 1}, {Loud("right"): 1})
compare({Loud("left"): 1}, {Loud("right"): 2})
compare({Loud("left"): 1}, {})
compare({}, {})
compare_mixed(Loud("left"), Always())
compare_deep({"a": {1: [1], 2: []}, "b": {}}, {"b": {}, "a": {2: [], 1: [1]}})
compare_deep({"a": {1: [1], 2: []}, "b": {}}, {"b": {}, "a": {2: [], 1: [2]}})
compare_deep({"a": {1: [1], 2: []}}, {"a": {3: [1], 2: []}})
