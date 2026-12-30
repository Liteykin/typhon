"""Keys and items of sets that can't have a hash, or that this version can't look up."""


class Odd:
    def __eq__(self, other: object) -> bool:
        return True


def f() -> None:
    pass


print({[1]: 2}, {{1}}, {(1, [2])}, {f: 1}, {Odd()}, {frozenset([1]): 1}, {(f,): 1})
found: dict[list[int], int] = {}
seen: set[dict[str, int]] = set()
either: dict[int | list[int], int] = {}
print({1: 2} | {"a": 1}, {1} | {"a"}, {1: 2} + {3: 4}, {1} + {2}, {1} < [2], {1} & [1])
print(hash([1]), hash({1}), hash(Odd()))
names = {"a": 1}
names[1] = 5
names["b"] = "c"
print(names[1], names.get(1), names.pop(1), 1 in names, names.setdefault("a", "b"))
names.update([(1, 2)])
names.update({1: 2})
names.update(b="c")
