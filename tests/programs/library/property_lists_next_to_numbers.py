"""`plistlib` in a program where a dictionary has keys that are no texts."""

import plistlib
from typing import Any

things: list[Any] = [{1: "one"}, {2.5: 1, 4: 2}, {"b": 1, "a": [True, {"c": 2.5}]}, {"x": {3: "y"}}]
for thing in things:
    for fmt in (plistlib.FMT_XML, plistlib.FMT_BINARY):
        for is_sorted in (True, False):
            try:
                data = plistlib.dumps(thing, fmt=fmt, sort_keys=is_sorted)
                print(len(data), plistlib.loads(data))
            except TypeError as e:
                print(e)
            print(len(plistlib.dumps(thing, fmt=fmt, sort_keys=is_sorted, skipkeys=True)))
