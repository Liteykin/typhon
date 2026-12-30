"""`in` for the keys, values and entries of a dictionary, with a value that can be `None`."""


def look(counts: dict[str, int], count: int | None) -> None:
    if count in counts.values():
        print("count", count)
    if 0 < 1 in counts.values():
        print("chain")
    keys, entries = counts.keys(), counts.items()
    if "a" in keys and ("a", 1) in entries:
        print("kept")


look({"a": 1}, 1)
look({"b": 2}, None)
