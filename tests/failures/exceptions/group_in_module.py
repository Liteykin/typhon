"""A group that `except*` makes in the module itself has no place of its own."""

try:
    raise ExceptionGroup("all", [ValueError(1), TypeError(2)])
except* ValueError:
    raise KeyError("a")
except* TypeError:
    raise KeyError("b")
