"""How often a key is asked for its hash."""

import sys

ONE = len(sys.argv)


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Loud) and other.name == self.name

    def __hash__(self) -> int:
        print(f"#{self.name}", end=" ")
        return len(self.name)


def main() -> None:
    a, b = Loud("a"), Loud("bb")
    counts: dict[Loud, int] = {}
    counts[a] = 1
    print("set")
    counts[a] += ONE
    print("add")
    if a in counts:
        print(counts[a], "in and get")
    counts[b] = counts.get(b, 0) + 1
    print("get and set")
    if b not in counts:
        counts[b] = 0
    print("not in")
    for key in counts:
        print(counts[key], "loop")
    lists: dict[Loud, list[int]] = {}
    lists.setdefault(a, []).append(1)
    lists.setdefault(a, []).append(1)
    lists.setdefault(b, []).append(1)
    lists.setdefault(b, [5]).append(2)
    texts = {a: "x"}
    print(texts.setdefault(b, "y"), texts.setdefault(a, "z"), texts.setdefault(b, "z"), texts[b])
    maybe: dict[Loud, list[int] | None] = {a: None}
    print(maybe.setdefault(a, [1]), maybe.setdefault(b, None), maybe.setdefault(b, [2]), "setdefault")
    lists[a].append(3)
    print(lists.pop(a), "pop")
    seen = {a}
    if a not in seen:
        seen.add(a)
    seen.add(a)
    seen.discard(a)
    print(len(seen), "set")
    pair = (a, 1)
    pairs = {pair: 1}
    pairs[pair] += 1
    print(pairs[pair], pair in pairs, "pairs")


main()
