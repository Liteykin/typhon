"""Variables that were tested for `None` before a loop, and get a new value in each round."""


def steps(xs: list[int], last: int | None) -> list[tuple[int, int]]:
    out: list[tuple[int, int]] = []
    if last is None:
        return out
    for x in xs:
        out.append((last, x))
        last = x
    return out


def longest(sizes: dict[str, int], best: str | None) -> str:
    if best is None:
        return ""
    for name, size in sizes.items():
        if len(best) < size:
            best = name
    for i, name in enumerate(sizes):
        best += name
        best = name if i % 2 else best
    return best


def nested(rows: dict[str, list[int]], last: int | None, name: str | None) -> str:
    if last is None or name is None:
        return "-"
    for key, values in rows.items():
        for i, value in enumerate(values):
            last = value + i
            for a, b in zip(values, range(3)):
                last = a
                if b == 2:
                    name = key
                    break
        name = name + key + str(last + 1)
    return name


def limits(xs: list[int], high: int | None, low: int | None, word: str | None) -> str:
    if high is None or low is None or word is None:
        return "none"
    for x in xs:
        high = max(high, x)
        low = min(x, low) if x else low
        word = word or "empty"
        word += str(x)
    for x in xs:
        high = max(xs)
        low = low - x if x > 1 else -low
        word = "a" if x else f"{word}!"
    return f"{high + 1} {low + 1} {word.upper()}"


def cleaned(rows: list[tuple[str, int]], name: str | None) -> str:
    if not name:
        return "?"
    for row in rows:
        found = row[0]
        if row[1] > 1:
            name = row[0]
        elif row[1] == 1:
            name = found + name
        try:
            name = str(int(name))
        except ValueError:
            name = name.strip()
    return name.upper()


def known(xs: list[int | None], last: int | None) -> int:
    if last is None:
        return 0
    for x in xs:
        if x is not None:
            last = last * 2 + x
    return last


def lost(xs: list[int | None], last: int | None) -> int:
    if last is None:
        return 0
    all = 0
    for x in xs:
        all += 100 if last is None else last
        last = x
    return all


def set_again(xs: list[int], last: int | None) -> int:
    if last is None:
        return 0
    all = 0
    for x in xs:
        y: int | None = x
        if x > 1:
            y = None
        if last is None:
            all += 100
        last = y
    return all


print(steps([1, 2], 3), steps([1], None))
print(longest({"abc": 1, "d": 3}, "ab"))
print(nested({"a": [1, 2], "b": [], "c": [5, 6, 7]}, 1, "x"))
print(limits([3, 0, 5], 4, 2, "w"))
print(cleaned([("a", 1), (" b ", 2), ("c", 0)], "z"), cleaned([], None))
print(known([1, None, 3], 5), lost([None, 1, None], 5), set_again([1, 2, 3], 5))
