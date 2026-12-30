"""`warnings` that a program shows in its own format, and more kinds of filters."""

import sys
import warnings
from typing import TextIO
class Note(UserWarning):
    pass
def fmt(message: Warning | str, category: type[Warning], filename: str, lineno: int, line: str | None = None) -> str:
    return f"<{category.__name__}:{lineno}: {message} {line}>\n"
def show(
    message: Warning | str, category: type[Warning], filename: str, lineno: int, file: TextIO | None = None,
    line: str | None = None,
) -> None:
    print(warnings.formatwarning(message, category, filename, lineno, line), end="")
warnings.formatwarning = fmt
warnings.showwarning = show
warnings.warn("second", Note)
warnings.showwarning(Note("direct"), Note, "x.py", 5, None, None)
warnings.showwarning(Note("direct"), Note, "x.py", 5, sys.stdout, "own line")
for i in range(3):
    warnings.warn(f"text {i % 2}")
warnings.warn("res", ResourceWarning)
warnings.simplefilter("always", ResourceWarning)
warnings.warn("res", ResourceWarning, source=[])
warnings.warn(Note("own"), None)
warnings.filterwarnings("error", module="__main__", message=".*bad")
try:
    warnings.warn("a BAD one")
except UserWarning as e:
    print("raised", e, type(e).__name__)
warnings.filterwarnings("ignore", module="other")
warnings.warn("good one")
warnings.warn_explicit("text", Note, "/a/other.py", 3)
warnings.warn_explicit("text", Note, "/a/another.py", 3)
warnings.warn_explicit("text", Note, "/a/another.py", 3, "other")
warnings.simplefilter("ignore", append=True)
warnings.warn("still")
warnings.filterwarnings("once", "o")
for i in range(3):
    warnings.warn("on")
warnings.warn("on")
warnings.warn_explicit("on", Note, "/a/another.py", 3)
warnings.warn_explicit("on", Note, "/a/another.py", 4)
with warnings.catch_warnings(record=True, action="error", category=Note) as log:
    warnings.warn("x")
    try:
        warnings.warn(Note("y"))
    except Note as e:
        print(repr(e))
print([(str(m.message), m.category.__name__, m.lineno, m.file, m.line, m.source) for m in log])
