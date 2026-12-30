"""Filters of `warnings`, what `catch_warnings` records, and another way to show them."""

import contextlib
import io
import sys
import warnings
from os.path import basename
def f() -> None:
    warnings.warn("plain")
def show(message: Warning | str, category: type[Warning], filename: str, lineno: int, file: object = None, line: str | None = None) -> None:
    print("SHOWN", message, category.__name__, filename.rsplit("/", 1)[-1], lineno, file, line)
out = io.StringIO()
with contextlib.redirect_stderr(out):
    for i in range(2):
        f()
print(basename(out.getvalue()), end="")
with warnings.catch_warnings(record=True) as w:
    print(w)
    f()
    f()
    warnings.simplefilter("always")
    f()
    f()
    print(len(w), [str(x.message) for x in w], w[0].category, w[0].lineno, w[0].module)
    warnings.simplefilter("once")
    f()
    f()
    warnings.simplefilter("module")
    f()
    f()
    warnings.warn("plain")
    print(len(w))
    warnings.simplefilter("default")
    f()
    f()
    print(len(w))
old = warnings.showwarning
warnings.showwarning = show
f()
warnings.simplefilter("error")
try:
    f()
except UserWarning as e:
    print(repr(e))
warnings.resetwarnings()
f()
warnings.warn("d", DeprecationWarning)
warnings.warn("d", PendingDeprecationWarning)
warnings.filterwarnings("ignore", "d+", category=DeprecationWarning)
warnings.warn("dd", DeprecationWarning)
warnings.warn("e", DeprecationWarning)
print(warnings.formatwarning("m", UserWarning, "nofile.py", 3), end="")
print(warnings.formatwarning("m", UserWarning, "nofile.py", 3, "  code x  "), end="")
warnings.warn_explicit("exp", UserWarning, "nofile.py", 7)
warnings.warn_explicit("exp", UserWarning, "nofile.py", 7)
warnings.showwarning = old
for bad in ("x", "Error"):
    try:
        warnings.simplefilter(bad)
    except ValueError as e:
        print(e)
print(repr(warnings.catch_warnings()), repr(warnings.catch_warnings(record=True)))
c = warnings.catch_warnings()
with c:
    try:
        with c:
            pass
    except RuntimeError as e:
        print(e)
try:
    warnings.catch_warnings().__exit__(None, None, None)
except RuntimeError as e:
    print(e)
with warnings.catch_warnings(action="ignore", category=UserWarning):
    f()
print(repr(warnings.WarningMessage(UserWarning("m"), UserWarning, "f", 3)))


def ask(module: str | None, file: str) -> str:
    with warnings.catch_warnings(record=True) as seen:
        warnings.resetwarnings()
        warnings.filterwarnings("ignore", module="shown")
        warnings.filterwarnings("ignore", module="<unknown>")
        warnings.filterwarnings("ignore", module="<string>")
        warnings.filterwarnings("ignore", module="/a/b")
        warnings.filterwarnings("ignore", module=r"c\.d")
        if module is None:
            warnings.warn_explicit("text", UserWarning, file, 1)
        else:
            warnings.warn_explicit("text", UserWarning, file, 1, module=module)
        return "seen" if seen else "hidden"


def by_file() -> None:
    for module, file in (
        (None, ""), (None, "<string>"), (None, "<other>"), (None, "/a/b.py"), (None, "/x/c/d.py"),
        (None, "/x/c/d/__init__.py"), (None, "/x/shown"), ("shown", "/x"), ("other", "/a/b.py"),
    ):
        print(module, file, ask(module, file))
    warnings.showwarning(UserWarning("to a file"), UserWarning, "x.py", 5, sys.stdout, "code")
    print(warnings.formatwarning("a", UserWarning, "x.py", 5, "  line  "), end="")


by_file()
