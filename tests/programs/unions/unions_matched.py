"""`match x: case int()` for the types of a union."""


def parse(text: str) -> int | float | str:
    if text.isdigit():
        return int(text)
    try:
        return float(text)
    except ValueError:
        return text


def tell(x: int | float | str | list[int] | None) -> str:
    match x:
        case None:
            return "nothing"
        case int():
            return f"int {x}"
        case float():
            return f"float {x:.2f}"
        case str():
            return f"str {x!r}"
        case _:
            return f"list {len(x)} {x}"


for text in ["12", "1.5", "abc", ""]:
    value = parse(text)
    print(tell(value), value)
print(tell([1, 2, 3]), tell(None))


def pick(flag: bool) -> int | str:
    return 1 if flag else "one"


a = pick(True)
b = pick(False)
print(a, b, a == 1, b == "one", a == b, a != b, a == "one", b == 1)
print(a in [1, 2], "one" == b)
t: tuple[int | str, float] = (1, 2.0)
print(t)
t = ("x", 2.0)
print(t, t[0])
both = [pick(True), pick(False)]
print(both, both == [1, "one"], both == [1, "two"], both.count(1), "one" in both)
print(str(a) + str(b), f"{a}-{b}", hash(a) == hash(1), hash(b) == hash("one"))
if a:
    print("true")
if isinstance(a, int) and a > 0:
    print("positive", a)
if isinstance(b, str) and b.startswith("o"):
    print("starts", b)
print(isinstance(a, (int, str)))
