"""`type Json = ... | list[Json]`: a type that contains itself, in functions that call themselves."""

type Json = None | bool | int | float | str | list[Json] | dict[str, Json]


def depth(x: Json) -> int:
    if isinstance(x, list):
        return 1 + max((depth(y) for y in x), default=0)
    if isinstance(x, dict):
        return 1 + max((depth(y) for y in x.values()), default=0)
    return 0


def total(x: Json) -> float:
    match x:
        case bool() | None | str():
            return 0.0
        case int() | float():
            return float(x)
        case list():
            return sum((total(y) for y in x), 0.0)
        case dict():
            return sum((total(y) for y in x.values()), 0.0)


a: Json = {"name": "x", "sizes": [1, 2.5, [True, None]], "inner": {"a": {"b": 3}}}
print(a)
print(depth(a), total(a), depth([]), depth(3))
b: list[Json] = [1, "a", None, [1, [2, [3]]], {"k": []}]
print(b, len(b), b[0], b[3], b[1] == "a", b == [1], b[3] == [1, [2, [3]]])
b.append(b[3])
b.append({"x": b[4]})
print(b)
for item in b:
    if isinstance(item, str):
        print("text", item.upper())
    elif item is None:
        print("nothing")
    elif isinstance(item, (int, float)):
        print("number", item + 1)
    elif isinstance(item, list):
        print("list", len(item))
    else:
        print("dict", sorted(item))
