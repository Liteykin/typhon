"""`IOError` and `EnvironmentError` are `OSError`, and exceptions that programs seldom raise."""


def load(name: str) -> str:
    try:
        with open(name) as f:
            return f.read()
    except IOError as e:
        return f"{type(e).__name__} {e}"


print(load("/nowhere/at all"))
for problem in [SyntaxError("a"), IndentationError("b"), StopAsyncIteration(), ResourceWarning("c")]:
    try:
        raise problem
    except SyntaxError as e:
        print("syntax", repr(e))
    except Warning as e:
        print("warning", repr(e))
    except Exception as e:
        print("other", repr(e))
try:
    raise EnvironmentError("x")
except OSError as e:
    print(repr(e))
