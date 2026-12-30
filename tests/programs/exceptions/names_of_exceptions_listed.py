"""`dir` lists `__notes__` once an exception has any, and everything in order."""


class Failed(Exception):
    def __init__(self, code: int) -> None:
        super().__init__(code)
        self.code = code


def show(error: BaseException) -> None:
    names = dir(error)
    print([name for name in names if "note" in name or "code" in name], names == sorted(names))


errors = [ValueError("a"), Failed(1)]
for error in errors:
    show(error)
    error.add_note("one")
    show(error)
    del error.__notes__
    show(error)
    error.__notes__ = []
    show(error)
