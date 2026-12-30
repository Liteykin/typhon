"""What a program can't take from `builtins`, and names of modules that something else takes."""

import json
import struct
from builtins import help

form = "<" + "i" * 2
print(struct.pack(form, 1, 2))


def read(json: str) -> object:
    return json.loads(json)


print(read("1"), json.dumps(5))
