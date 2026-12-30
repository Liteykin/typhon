"""Methods that only a class further down has in place of the built-in ones."""


class Base(dict[str, int]):
    pass


class Child(Base):
    def __getitem__(self, key: str) -> int:
        return 42

    def __setitem__(self, key: str, value: int) -> None:
        print("set", key, value)
        super().__setitem__(key, value * 2)

    def __len__(self) -> int:
        return 1000

    def __contains__(self, key: object) -> bool:
        return key == "yes"

    def __repr__(self) -> str:
        return "Child!"


def f(b: Base) -> int:
    b["y"] = 3
    b["y"] += 1
    print(len(b), "y" in b, "yes" in b, b, b.get("y"), [k for k in b], b.items(), b == {"y": 8}, bool(b))
    return b["x"] if "x" in b else b["y"]


print(f(Child()), f(Base()), f(Base({"x": 9})))
