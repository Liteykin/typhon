"""What `[...]` takes: numbers for lists and texts, keys for dictionaries."""


class Grid:
    def __getitem__(self, place: tuple[int, int]) -> int:
        return 1

    def __setitem__(self, place: tuple[int, int], value: int) -> None:
        pass


def f(xs: list[int], s: str, d: dict[str, int], g: Grid, t: tuple[int, str], n: int, r: range) -> None:
    print(xs["a"], s["a"], d[1], g[1], g["a", 1], t[5], t[n], n[0], r["a"], t["a"], xs[None])
    xs["a"] = 1
    s[0] = "b"
    t[0] = 1
    d[1] = 1
    g[1, 2] = "a"
    n[0] = 1
    r[0] = 1
    del s[0], t[0], g[1, 2], n[0], d[1], xs["a"], xs[1:"a"]
    xs[0:1] = 5
    xs[0:1] = ["a"]
    xs[::2] += [1]
