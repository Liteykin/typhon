# Unix: register unregister
# Later: dump_traceback dump_traceback_later cancel_dump_traceback_later dump_c_stack register unregister
# A program always says where it stopped, so there is nothing to turn on.
from io import TextIOBase

_is_enabled = False

def enable(file: TextIOBase | int | None = None, all_threads: bool = True, c_stack: bool = True) -> None:
    global _is_enabled
    _is_enabled = True

def disable() -> bool:
    global _is_enabled
    was_enabled = _is_enabled
    _is_enabled = False
    return was_enabled

def is_enabled() -> bool:
    return _is_enabled
