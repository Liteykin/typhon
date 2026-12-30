"""One function for a dog, a cat, a number or nothing, and lists and keys of several types."""


class Dog:
    def __init__(self, name: str) -> None:
        self.name = name

    def speak(self) -> str:
        return self.name + ": woof"


class Cat:
    def __init__(self, name: str) -> None:
        self.name = name

    def speak(self) -> str:
        return self.name + ": meow"


def act(x: Dog | Cat | int | None) -> str:
    if x is None:
        return "nobody"
    if isinstance(x, int):
        return str(x)
    return x.speak()


print(act(Dog("a")), act(Cat("b")), act(3), act(None))
who: list[Dog | Cat | str] = [Dog("a"), "text", Cat("c")]
for w in who:
    if isinstance(w, Dog):
        print("dog", w.name)
    elif isinstance(w, (Cat, str)):
        print("other", w.speak() if isinstance(w, Cat) else w)
for w in who:
    print(w if isinstance(w, str) else w.speak())
names = [w.name for w in who if not isinstance(w, str)]
print(names)


def dump(x: "int | float | str | bool | None | list[int] | dict[str, int]", level: int = 0) -> str:
    if x is None:
        return "null"
    if isinstance(x, bool):
        return "true" if x else "false"
    if isinstance(x, (int, float)):
        return str(x)
    if isinstance(x, str):
        return '"' + x + '"'
    if isinstance(x, list):
        return "[" + ", ".join(str(i) for i in x) + "]"
    return "{" + ", ".join(f'"{k}": {v}' for k, v in x.items()) + "}"


print(dump(None), dump(True), dump(1), dump(1.5), dump("s"), dump([1, 2]), dump({"a": 1}))


def both(a: int | str, b: int | str) -> int | str:
    if isinstance(a, int) and isinstance(b, int):
        return a + b
    return str(a) + str(b)


print(both(1, 2), both("a", 2), both(1, "b"))
table: dict[tuple[int | str, bool], int | None | str] = {}
table[(1, True)] = None
table[("a", False)] = "x"
table[("a", True)] = 7
print(table, table[(1, True)], table.get(("b", True)), (1, 1 == 1) in table)
for (key, flag), value in table.items():
    print(key, flag, value)
try:
    print(table[("zz", True)])
except KeyError as e:
    print("missing", e)
opt: int | str | None = table[("a", True)]
if opt is not None and not isinstance(opt, str):
    print(opt + 1)
print(sorted([str(k) for k, _ in table]))
values: list[int | str] = [3, "b", 1, "a"]
print(sorted(values, key=str), sorted(values, key=lambda v: (isinstance(v, str), str(v))))
print([v * 2 for v in values if isinstance(v, int)], list(filter(None, values)), list(map(str, values)))
values.remove("b")
values.insert(0, 9)
values[1] = "q"
print(values, values[::-1], values[1:3], values + ["z"], values * 2)
a, *b = values
print(a, b)
values.reverse()
print(values.pop(), values)
del values[0]
print(values, len(values), 9 in values)
print(tuple(values), set(values) == {"q", 3, 1})
