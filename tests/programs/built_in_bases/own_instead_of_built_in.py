"""Own methods in place of built-in ones, `super()`, and own constructors."""
import sys


class Loud(list[str]):
    def __init__(self, name: str, items: list[str]) -> None:
        super().__init__(items)
        self.name = name
        self.log: list[str] = []

    def append(self, item: str) -> None:
        self.log.append(f"append {item}")
        super().append(item.upper())

    def __getitem__(self, index: int) -> str:
        self.log.append(f"get {index}")
        return super().__getitem__(index) + "!"

    def __setitem__(self, index: int, value: str) -> None:
        self.log.append(f"set {index}")
        super().__setitem__(index, value)

    def __len__(self) -> int:
        return super().__len__() + 100

    def __contains__(self, item: object) -> bool:
        return isinstance(item, str) and super().__contains__(item.upper())

    def __repr__(self) -> str:
        return f"Loud({super().__repr__()})"


class Quiet(list[int]):
    def __init__(self, count: int) -> None:
        self.count = count
        for i in range(count):
            self.append(i * i)


class Default(dict[str, list[int]]):
    def __missing__(self, key: str) -> list[int]:
        value: list[int] = [len(key)]
        self[key] = value
        return value


class Lower(dict[str, int]):
    def __setitem__(self, key: str, value: int) -> None:
        super().__setitem__(key.lower(), value)

    def __getitem__(self, key: str) -> int:
        return super().__getitem__(key.lower())

    def __contains__(self, key: object) -> bool:
        return isinstance(key, str) and super().__contains__(key.lower())

    def __delitem__(self, key: str) -> None:
        super().__delitem__(key.lower())


class Tag(str):
    def __init__(self, text: str) -> None:
        self.size = len(text)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, str) and self.lower() == other.lower()

    def __hash__(self) -> int:
        return hash(self.lower())


class Even(set[int]):
    def add(self, item: int) -> None:
        if item % 2 == 0:
            super().add(item)


n = len(sys.argv)
loud = Loud("x", ["a", "b"])
loud.append("c")
loud[0] = "z"
print(loud[0], loud[-1], len(loud), "C" in loud, "c" in loud, "q" in loud, loud, str(loud), f"{loud}", list(loud), loud.log, loud.name)
loud.extend(["d"])
loud += ["e"]
print([x for x in loud], loud.index("d"), loud.pop(), sorted(loud), loud.log, loud == ["z", "b", "C", "d"], loud * 2, bool(loud))
quiet = Quiet(n + 3)
print(quiet, quiet.count, sum(quiet), quiet[1:])
d = Default()
d["ab"].append(n)
d["ab"].append(2)
print(d, d.get("zz"), len(d), "zz" in d, d["zzz"], d)
low = Lower()
low["A"] = 1
low["B"] = n
print(low, low["a"], low["A"], "A" in low, "b" in low, low.get("A"), low.get("a"), len(low))
low.update({"C": 3})
low["a"] += 10
del low["B"]
print(low, list(low.items()))
low2 = Lower({"Q": 1})
print(low2, "Q" in low2, "q" in low2)
tag = Tag("Hello")
print(tag, tag.size, tag == "hello", tag == "HELLO", tag != "hello", "hello" == tag, tag == Tag("hELLO"), len({tag, Tag("HELLO")}), hash(tag) == hash("hello"))
even = Even()
even.add(1)
even.add(2)
even.update([3, 4])
print(sorted(even), even, Even([1, 2]))
try:
    low["nope"]
except KeyError as error:
    print("no", error)
