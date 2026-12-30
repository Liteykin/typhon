"""An object with its own methods where the built-in type is wanted."""

class Upper(dict[str, int]):
    def __setitem__(self, key: str, value: int) -> None:
        super().__setitem__(key.upper(), value)

    def __getitem__(self, key: str) -> int:
        return super().__getitem__(key.upper())


def f(d: dict[str, int]) -> int:
    d["x"] = 5
    return d["x"]


u = Upper()
u["a"] = 1
print(u["a"], u)
print(f(u))
