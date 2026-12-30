"""All ways to test whether an `__exit__` got an exception, with one that is false."""

import sys


class Quiet(Exception):
    def __bool__(self) -> bool:
        return False


class Guard:
    def __enter__(self) -> None:
        pass

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> bool:
        if kind:
            print("some", error)
        names = {kind: 1}
        print(len(names), kind is Quiet, kind and kind.__name__, not kind, bool(trace))
        if trace:
            print("traced")
        while not kind:
            break
        return True if error is not None else False


with Guard():
    raise Quiet("q" * len(sys.argv))
with Guard():
    pass
