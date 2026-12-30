"""`in` for the keys and the entries of a dictionary, with a key that can be `None`."""


def look(counts: dict[str, int], key: str | None, count: int | None) -> None:
    if key in counts.keys():
        print("key", key)
    if (key, count) in counts.items():
        print("both")
