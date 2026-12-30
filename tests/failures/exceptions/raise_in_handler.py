"""The code in an `except` fails with the same kind of exception."""


def f(d: dict[str, int], k: str) -> int:
    try:
        return d[k]
    except KeyError:
        return d["other"]


print(f({"a": 1, "other": 2}, "b"))
print(f({"a": 1}, "b"))
