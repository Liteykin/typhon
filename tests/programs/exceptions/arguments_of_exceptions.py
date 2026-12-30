"""`args`, `str` and `repr` of exceptions with no, one and several arguments."""


class Custom(Exception):
    def __init__(self, name: str, reason: str) -> None:
        super().__init__(name, reason)
        self.reason = reason


class Shown(Exception):
    args_seen = 0


def fail(kind: int) -> None:
    if kind == 0:
        raise ValueError("plain")
    if kind == 1:
        raise KeyError("it's \"both\" \\ \n\t\x01\u00e9\u200b😀")
    if kind == 2:
        raise Custom("n", "r's")
    if kind == 3:
        raise ValueError()
    if kind == 4:
        print({"a": 1}["missing key"])
    if kind == 5:
        print([1][kind])
    if kind == 6:
        raise ValueError("a", 'b"', "")
    if kind == 7:
        raise Shown("")
    raise RuntimeError("x" * 3)


for kind in range(9):
    try:
        fail(kind)
    except Exception as e:
        print(type(e).__name__, e.args, len(e.args), e)
        if e.args:
            print(repr(e.args[0]), e.args == (str(e),))
try:
    fail(2)
except Custom as e:
    first, second = e.args
    print(first, second, e.reason, *e.args)
error = ValueError("one", "two")
print("-".join(error.args), [a.upper() for a in error.args], "one" in error.args)
