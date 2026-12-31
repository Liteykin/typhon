"""A name after `except` that stands for no class at all catches nothing."""

NOTHING: tuple[()] = ()

try:
    print(int("x"))
except NOTHING:
    print("never")
