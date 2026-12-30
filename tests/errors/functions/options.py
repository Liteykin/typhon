"""`**options` with wrong values, with names twice, and for functions that have none."""


def show(title: str, **options: int) -> None:
    print(title, options)


def plain(a: int, b: int = 2) -> None:
    print(a, b)


def untyped(**options) -> None:
    pass


names = {"a": 1}
words = {"a": "b"}
show("a", x="b")
show("a", x=1, x=2)
show("a", **words)
show("a", **names, **names)
show(1, **names)
show(**names)
show("a", "b", c=1)
plain(**names)
plain(1, **names)
print("a", **names)
print(sorted([1], **names))
[1].sort(**names)
"a".split(**names)
