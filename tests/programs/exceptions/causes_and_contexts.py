"""What an exception follows, and how a program changes that."""

import sys


class Problem(Exception):
    def __init__(self, text: str, code: int) -> None:
        super().__init__(text)
        self.code = code


def convert(text: str) -> int:
    try:
        return int(text)
    except ValueError as error:
        raise Problem(f"no number: {text}", 3) from error


def again(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        raise Problem("again", 4)


def quiet(text: str) -> int:
    try:
        return int(text)
    except ValueError:
        raise Problem("quiet", 5) from None


given = sys.argv[1] if len(sys.argv) > 1 else "x7"
for run in [convert, again, quiet]:
    try:
        print(run(given))
    except Problem as problem:
        print(problem, problem.code)
        print(repr(problem.__cause__), repr(problem.__context__), problem.__suppress_context__)
        print(problem.__cause__ is problem.__context__, problem.__cause__ is None)
        if problem.__context__ is not None:
            print(type(problem.__context__).__name__, problem.__context__.__context__)

error = KeyError("k")
print(error.__cause__, error.__context__, error.__suppress_context__)
error.__cause__ = ValueError("why")
print(repr(error.__cause__), error.__suppress_context__)
error.__suppress_context__ = False
error.__context__ = error.__cause__
error.__cause__ = None
print(error.__cause__, repr(error.__context__), error.__suppress_context__)
try:
    raise error
except KeyError as same:
    print(same is error, repr(same.__context__))


def chain(error: BaseException | None) -> list[str]:
    names: list[str] = []
    while error is not None:
        names.append(type(error).__name__)
        error = error.__cause__ or error.__context__
    return names


try:
    try:
        try:
            print([1, 2][len(given) + 5])
        except IndexError as first:
            raise KeyError("second") from first
    except KeyError:
        raise RuntimeError("third")
except RuntimeError as last:
    print(chain(last))
