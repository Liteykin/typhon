import sys
import traceback


def deep(n: int) -> int:
    if n == 0:
        return 1 // (len(sys.argv) - 1)
    return deep(n - 1)


def outer() -> None:
    try:
        deep(2)
    except ZeroDivisionError as error:
        raise ValueError("bad\nvalue") from error


try:
    outer()
except ValueError as error:
    print(traceback.format_exc())
    print(traceback.format_exception(error))
    print(traceback.format_exception(error, chain=False, limit=1))
    print(traceback.format_exception(error, limit=-1))
    print(traceback.format_exception_only(error))
    traceback.print_exc(file=sys.stdout)
    print(sys.exception() is error)
print(sys.exception(), traceback.format_exc())
try:
    try:
        print([1][len(sys.argv) + 2])
    except IndexError:
        print({"b": 1}["a" * len(sys.argv)])
except KeyError:
    traceback.print_exc(file=sys.stdout)
    traceback.print_exc(file=sys.stdout, chain=False)
