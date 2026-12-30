"""Handlers and formatters whose values a program sets for one object or a class."""

import logging
import sys

h = logging.StreamHandler(sys.stdout)
h.terminator = "!\n"
f = logging.Formatter("%(asctime)s %(message)s")
f.default_msec_format = "%s.%03d"
f.default_time_format = "%Y"
f.default_msec_format = None
h.setFormatter(f)
r = logging.makeLogRecord({"name": "n", "levelno": 20, "msg": "hi", "created": 0.0, "msecs": 5.0})
h.handle(r)


class Bare(logging.StreamHandler):
    terminator = ";\n"


class Plain(logging.Formatter):
    default_time_format = "%d"
    default_msec_format = None


b = Bare(sys.stdout)
b.setFormatter(Plain("%(asctime)s %(message)s"))
b.handle(r)
b.terminator = "?\n"
b.handle(r)
print(logging.StreamHandler.terminator == "\n", Plain.default_time_format, logging.Formatter.default_time_format)
