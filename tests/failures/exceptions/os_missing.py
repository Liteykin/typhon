"""`os.listdir` of a folder that doesn't exist."""

import os


def count(path: str) -> int:
    return len(os.listdir(path))


print(count("tests/programs") > 10)
print(count("tests/nothing"))
