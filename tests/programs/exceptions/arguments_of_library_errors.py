"""The `args` of errors that the library makes, in a program where they can be anything."""

import gettext
import sys


class Own(Exception):
    pass


try:
    raise Own(len(sys.argv), 2.5)
except Own as error:
    print(error.args[1])
    error.args = ("changed", None)
    print(error.args, error, repr(error))
try:
    gettext.translation("none", "/nowhere", ["de"])
except OSError as error:
    print(error.args, error, repr(error))
try:
    open("/nowhere/none")
except OSError as error:
    print(error.args, error, repr(error), error.filename)
missing = FileNotFoundError(2, "a text", "a name")
print(missing.args, missing, missing.filename)
print(FileNotFoundError(2, "a text").args, OSError("text").args, OSError().args)
