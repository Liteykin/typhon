"""Warnings about files and modules that a program names, and those that it shows and formats itself."""

import contextlib
import io
import warnings


def explicit(filename: str, module: str | None, text: str = "explicit", line: int = 3) -> str:
    """Warns about a place, and says what happened."""
    try:
        with warnings.catch_warnings(record=True) as log:
            warnings.filterwarnings("error", module=r"parts\.inner$")
            warnings.filterwarnings("ignore", module="<gen")
            warnings.filterwarnings("ignore", module="<unknown>")
            warnings.filterwarnings("ignore", message="quiet", lineno=7)
            warnings.warn_explicit(text, UserWarning, filename, line, module)
            return f"{[(str(each.message), each.filename, each.lineno) for each in log]}"
    except UserWarning as warning:
        return f"raised {warning}"


for place in ("a.py", "parts/inner.py", "lib/parts/inner.py", "lib/parts/inner/__init__.py", "parts/inner", "parts/inner.pyx",
              "<generated>", "<other>", "", "parts/other.py"):
    print(repr(place), explicit(place, None), explicit(place, "parts.inner"), explicit(place, "x.parts.inner"))
print(explicit("a.py", None, "quiet", 7), explicit("a.py", None, "quiet", 8), explicit("a.py", None, "Quietly", 7))

for action in ("sometimes", "", "Error"):
    for set_filter in (warnings.simplefilter, warnings.filterwarnings):
        try:
            set_filter(action)
        except ValueError as error:
            print("ValueError:", error)

# The functions that show a warning work on their own too.
out = io.StringIO()
warnings.showwarning(UserWarning("by hand"), UserWarning, "none.py", 12, out)
warnings.showwarning(UserWarning("with a line"), RuntimeWarning, "none.py", 12, out, "    code = 1  ")
warnings.showwarning("only a text", FutureWarning, "none.py", 1, out, "")
print(out.getvalue(), end="")
print(repr(warnings.formatwarning("text", UserWarning, "none.py", 5)))
print(repr(warnings.formatwarning(DeprecationWarning("old"), DeprecationWarning, "none.py", 5, "  old()\n")))
with warnings.catch_warnings(record=True) as log:
    warnings.showwarning(UserWarning("recorded"), UserWarning, "none.py", 12, None, "code")
    each = log[0]
    print(len(log), each.message, each.category.__name__, each.filename, each.lineno, each.file is None, each.line)


class Full(io.StringIO):
    """A place where nothing fits."""

    def write(self, text: str) -> int:
        print("no room for", len(text) > 10)
        raise OSError("full")


with contextlib.redirect_stderr(Full()):
    warnings.warn("nobody reads this")
print("went on")
