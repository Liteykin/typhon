"""The `args` of errors for text and bytes that don't fit."""

import sys

letter = "\u00e9" * len(sys.argv)
try:
    letter.encode("ascii")
except UnicodeEncodeError as error:
    print(error.args, len(error.args))
try:
    letter.encode()[1:].decode()
except UnicodeDecodeError as error:
    encoding, data, start, end, reason = error.args
    print(encoding, data, start, end, reason)
