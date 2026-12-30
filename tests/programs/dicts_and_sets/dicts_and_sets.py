"""What dictionaries and sets do every day."""


def count(words: list[str]) -> dict[str, int]:
    found: dict[str, int] = {}
    for word in words:
        found[word] = found.get(word, 0) + 1
    return found


def main() -> None:
    d = {"a": 1, "b": 2}
    print(d, len(d))
    d["c"] = 3
    d["a"] += 10
    print(d["a"], d.get("x"), d.get("b"), d.get("zz", 7))
    print("a" in d, "x" in d, "x" not in d)
    for k in d:
        print(k, end=" ")
    print()
    for k, v in d.items():
        print(k, v, end=";")
    print()
    print(list(d.values()), sum(d.values()), sorted(d), max(d.values()))
    del d["b"]
    print(d, d.pop("a"), d, d.pop("q", -1))
    print(d.setdefault("k", 5), d.setdefault("k", 6), d)
    print(d.popitem(), d)
    d.update({"m": 1, "n": 2})
    print(d | {"m": 5, "z": 0}, d)
    d |= {"y": 9}
    e = d.copy()
    e["y"] = 0
    print(d, e, d == e, d != e)
    d.clear()
    print(d, bool(d), not d)
    print(count("a b a c b a".split()))
    squares = {i: i * i for i in range(10) if i % 2}
    print(squares, squares[3], 4 in squares)
    s = {3, 1, 2}
    print(s, 3 in s, len(s))
    s.add(10)
    s.add(1)
    s.discard(77)
    s.remove(3)
    print(s, s | {99, 5}, s & {1, 10}, s - {1}, s ^ {1, 4})
    print(s <= {1, 2, 10, 11}, s < s, s >= {1}, s == {1, 2, 10}, s.isdisjoint({4}))
    t = {x % 7 for x in range(50)}
    print(t, sorted(t, reverse=True))
    empty: set[int] = set()
    print(empty, set([5, 5, 6]), set("hello") == {"h", "e", "l", "o"})
    groups: dict[int, list[str]] = {}
    for word in ["one", "two", "three", "four", "five", "six"]:
        groups.setdefault(len(word), []).append(word)
    print(groups)
    grid = {(x, y): x * y for x in range(3) for y in range(3)}
    print(grid[(2, 2)], (1, 1) in grid, (5, 5) in grid, len(grid))
    grid[1, 2] = 100
    print(grid)
    seen = {(1, 2), (3, 4)}
    seen.add((1, 2))
    print(seen, (3, 4) in seen)
    f = {1.5: "x", 2.0: "y"}
    print(f, f[2.0], f[1.5])
    b = {True: 1, False: 0}
    print(b, b[1 > 0])
    nested = {"x": {"y": 1}, "z": {}}
    nested["z"]["w"] = 4
    nested["x"]["y"] += 1
    print(nested)
    print(dict([("a", 1), ("b", 2)]), dict(zip(["p", "q"], [1.0, 2.0])))
    print([k for k in {"a": 1}], {v: k for k, v in {"a": 1, "b": 2}.items()})


main()
