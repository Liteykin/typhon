"""The first item of a set or a dictionary, which `next` finds if there is one."""


def first(names: dict[str, int], numbers: set[int], mixed: dict[int | float, str]) -> None:
    if names:
        del names[next(iter(names))]
    print(names, next(iter(numbers)), next(iter(mixed), 0))
    print(next(iter(names.values())), next(iter(names.items())))


first({"a": 1, "b": 2}, {4}, {1: "a", 2.5: "b"})
s = {4}
print(next(iter(s)))
d = {4: 1}
if d:
    print(next(iter(d)))
try:
    print(next(iter(set[int]())))
except StopIteration:
    print("empty")
