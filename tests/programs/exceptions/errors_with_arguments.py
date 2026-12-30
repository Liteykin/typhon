"""Exceptions with several arguments, whose text says more than these."""

import errno
import sys
from pathlib import Path


class Gone(FileNotFoundError):
    pass


n = len(sys.argv)
for encoding, data in [("utf-8", b"ab\xff"), ("utf-8", b"a\xe2\x82"), ("ascii", b"\x80a"), ("utf-8", b"fine")]:
    try:
        print(data.decode(encoding))
    except UnicodeDecodeError as e:
        print(e, "|", repr(e))
        print(e.start, e.end, e.reason, e.encoding)
for encoding, text in [("ascii", "aé"), ("latin-1", "x€€"), ("ascii", "a😀")]:
    try:
        print(text.encode(encoding))
    except UnicodeEncodeError as e:
        print(e, "|", repr(e))
        print(e.start, e.end, e.reason, e.encoding)
try:
    raise UnicodeTranslateError("aé", n, 2, "no")
except UnicodeError as e:
    print(e, repr(e), type(e).__name__, isinstance(e, ValueError), e.start)
for error in (TabError("a"), PythonFinalizationError("b"), ImportCycleError("c")):
    try:
        raise error
    except (SyntaxError, RuntimeError, ImportError) as e:
        print(repr(e), e)
for path in ("no'where", "b c"):
    try:
        raise FileNotFoundError(errno.ENOENT, "No such file or directory", path)
    except OSError as e:
        print(e, repr(e), e.errno, e.strerror, e.filename)
for error in (PermissionError(13, "not yours"), Gone(2, "can't", "x"), FileExistsError(17, "there", Path("a/b")), TimeoutError("late")):
    print(error, repr(error), error.errno, error.strerror)
for wrong in (UnicodeDecodeError("utf-8", b"a\xff", 1, 2, "bad"), UnicodeDecodeError("utf-8", b"ab", 0, 2, "bad")):
    print(wrong, repr(wrong), wrong.start, wrong.end)
