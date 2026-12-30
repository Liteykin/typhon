"""The functions of `traceback` with something that is no exception."""

import traceback

try:
    print(1 // 0)
except ZeroDivisionError as error:
    traceback.print_exception(error.__class__, error, error.__traceback__)
    traceback.print_exception(max(type(error), type(error)), error, None)
    print(traceback.format_exception(5))
    print(traceback.format_exception_only([error][0].args))
