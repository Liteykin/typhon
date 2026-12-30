"""The names of classes that Python has under other names, or in other modules, than one would think."""

import csv
import datetime
import functools
import io
import itertools
import json
import os
import pathlib
import re
import struct
import sys
import unittest


def tell(value: object) -> None:
    print(type(value).__name__, type(value).__qualname__, type(value).__module__, type(value))


tell(io.StringIO("a"))
tell(struct.Struct("i"))
tell(csv.reader(["a"]))
tell(csv.writer(io.StringIO()))
tell(sys.version_info)
tell(sys.float_info)
tell(datetime.date(2020, 1, 1).isocalendar())
tell(pathlib.Path("a/b").parents)
tell(re.match("a", "a"))
tell(re.compile("a"))
tell(itertools.count(1))
print(type(itertools.tee([1, 2])[0]).__name__, type(functools.partial(max, "a")).__name__)
for _, group in itertools.groupby([1, 1, 2]):
    print(type(group).__name__)
print(unittest.SkipTest.__module__, unittest.TestCase.__module__, unittest.TestCase.__qualname__)
print(os.DirEntry.__module__, struct.Struct.__module__, json.JSONDecodeError.__module__, csv.Error.__module__)
try:
    json.loads("{")
except ValueError as error:
    print(type(error).__name__, type(error).__qualname__, type(error).__module__, type(error))
