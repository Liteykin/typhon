"""Groups of exceptions: how they look, and how they are taken apart."""

from collections.abc import Sequence


class BatchError(ExceptionGroup):
    def __init__(self, message: str, exceptions: Sequence[Exception]) -> None:
        super().__init__(message, exceptions)
        self.batch = len(exceptions)

    def derive(self, excs: Sequence[Exception]) -> "BatchError":
        return BatchError(self.message, excs)


def show(group: ExceptionGroup | None) -> None:
    print(repr(group))


def fails(kind: str) -> None:
    if kind == "value":
        raise ValueError("no number", 3)
    if kind == "key":
        raise KeyError(kind)
    if kind == "file":
        raise FileNotFoundError(2, "nothing there", "a.txt")


def all_of(kinds: list[str]) -> None:
    errors: list[Exception] = []
    for kind in kinds:
        try:
            fails(kind)
        except (ValueError, LookupError, OSError) as error:
            errors.append(error)
    if errors:
        raise ExceptionGroup(f"{len(errors)} of {len(kinds)} failed", errors)


some = ExceptionGroup("all", [ValueError(1), TypeError("x")])
print(some, some.message, some.exceptions, len(some.exceptions))
show(some)
show(ExceptionGroup("one", (ValueError(1),)))
show(ExceptionGroup("two", (ValueError(1), OSError())))
print(ExceptionGroup("one", [KeyError("k")]))

deep = ExceptionGroup("deep", [some, FileNotFoundError(2, "no"), ExceptionGroup("last", [KeyError("k")])])
for part in deep.split(ValueError) + deep.split(KeyError) + deep.split(RuntimeError) + deep.split(ExceptionGroup):
    show(part)
show(deep.subgroup(LookupError))
show(deep.subgroup(AssertionError))
show(deep.subgroup(lambda error: isinstance(error, (ValueError, OSError))))
show(deep.split(lambda error: len(str(error)) < 2)[1])
show(deep.derive([KeyError(3)]))
print(deep.split(ExceptionGroup)[0] is deep)

for kinds in ["value", "fine", "key"], ["fine"], ["file", "file"]:
    try:
        all_of(kinds)
        print("nothing failed")
    except ExceptionGroup as group:
        print(group)
        for error in group.exceptions:
            print("-", type(error).__name__, error)

batch = BatchError("batch", [ValueError(1), KeyError(2), ValueError(3)])
values, others = batch.split(ValueError)
print(batch, batch.batch, values, others)
if isinstance(values, BatchError):
    print("of the same class", values.batch)
print(isinstance(batch, Exception), isinstance(batch, ExceptionGroup))

for wrong in ([], ["x"]):
    try:
        ExceptionGroup("empty", [ValueError(name) for name in wrong])
        print("fine")
    except ValueError as problem:
        print(problem)
