"""Changes of items that only some of the types have."""


def f(a: list[int] | dict[str, int], b: list[int] | None, c: list[int] | str, d: tuple[int, str]) -> None:
    a[0] = 1
    a[0] += 1
    b[0] = 1
    b[0] += 1
    c[0] = 1
    d[0] = 1
    d[0] += 1
    del a[0]
    del d[0]
    c.append(1)
    b.append(1)
    a.append(1)
    print(5 in d, "a" in (1, 2), None in d)
    print(d[5], d[-3], d["a"], d[a])


def g(items: list[int], more: list[str]) -> None:
    items += more
    items.extend(more)
    items[0:1] = more
    items[0:1] = 5
    items[0:1] = "ab"
    del items["a"]
    items["a"] = 5
    items[1.5] += 1
    items[0], items[1] = more
    items.sort(key=5)
    items.remove("a")
    items.index("a")
    items.count(None)
    items.insert("a", 1)
    items.insert(0, "a")
    items.pop("a")
    print(items + more, items * 1.5, items @ more, divmod(items, 2), items + 5, -items, ~items, +more)


f([1], [1], [1], (1, "a"))
g([1], ["a"])
