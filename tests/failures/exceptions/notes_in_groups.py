"""Notes of groups and of what is in them, by all ways to get to them."""

import sys
import traceback
from typing import Any


class Noted(Exception):
    def __init__(self, text: str, *hints: str) -> None:
        super().__init__(text)
        for hint in hints:
            self.add_note(hint)

    def add_note(self, note: str) -> None:
        super().add_note(note.upper())


def show(error: BaseException) -> None:
    print("".join(traceback.format_exception_only(error)), end="")
    print(getattr(error, "__notes__", None))


show(Noted("a", "b", "c"))
show(ValueError("plain"))
group = ExceptionGroup("several", [ValueError("first"), Noted("second", "note")])
group.add_note("of the group")
group.exceptions[0].add_note("of the first")
try:
    raise group
except* ValueError as found:
    print(found.__notes__, [error.__notes__ for error in found.exceptions])
except* Noted as found:
    print(found.__notes__, repr(found))
thing: Any = ValueError(sys.argv[0][:0])
thing.add_note("any")
print(thing.__notes__, thing.__cause__, thing.__suppress_context__, thing.__traceback__ is None)
for name in ["__cause__", "__notes__", "__context__", "__traceback__", "nothing", "args", "with_traceback"]:
    print(name, hasattr(thing, name), hasattr(group, name))
print(getattr(thing, "__notes__"), getattr(group, "__cause__"))
setattr(group, "__cause__", ValueError("set"))
print(repr(group.__cause__), group.__suppress_context__)
del group.__notes__
print(hasattr(group, "__notes__"))
try:
    del group.__notes__
except AttributeError as missing:
    print(missing)
group.add_note("last\n")
raise group
