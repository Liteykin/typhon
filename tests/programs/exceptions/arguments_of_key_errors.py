"""The keys that a `KeyError` of Python has in its `args`, with all kinds of texts and numbers."""

import sys

print(1)
try:
    print({(1, 2.5): "a"}[len(sys.argv), 3.5])
except KeyError as error:
    print(error.args, error.args[0][1] + 1)
try:
    print({("a'\n\u00e9", True): "a"}["b\t'\"\\\u200b", False])
except KeyError as error:
    print(error.args, len(error.args[0][0]))
