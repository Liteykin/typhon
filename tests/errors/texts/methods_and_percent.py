"""Methods of text and formats with `%`, with other arguments than they take."""

from typing import Any


def f(s: str, x: int | None, parts: tuple[int, ...], pair: tuple[int, str] | None, any: Any) -> None:
    s.format(1)
    s.upper(1)
    s.replace("a")
    s.split("a", 1, 2)
    s.split("a", sep="b")
    s.split(sep="a", sep="b")
    s.center()
    s.missing()
    s.split(size=1)
    print("%d" % x, "%d %d" % parts, "%d %s" % pair, "%d %s" % (1,), "%d" % (1, 2), "%d" % "a")
    print("%d" % {"a": any}["a"])
    print(f"{any:{x}}", f"{x:d}", f"{s:d}", f"{x:.2f}", f"{any:.d}")
    s.encode(1)
    s.encode("latin-1", "strict", "a")
    s.join([1])
