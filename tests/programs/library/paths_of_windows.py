"""The functions of `ntpath`, which work for the text of a path on any system."""

import ntpath
import os
import sys

PATHS = [
    "C:\\Users\\ann\\notes.tar.gz", "c:/users/ann/", "C:notes.txt", "\\\\server\\share\\folder\\file", "//server/share",
    "\\\\?\\UNC\\server\\share\\x", "\\\\.\\device\\x", "..\\.\\a\\..\\b", "C:\\..\\..\\x", "", ".", "\\", "a//b\\\\c", ".bashrc",
]
for path in PATHS:
    print(repr(path), ntpath.splitroot(path), ntpath.splitdrive(path), ntpath.split(path), ntpath.splitext(path))
    print(repr(ntpath.normpath(path)), repr(ntpath.normcase(path)), ntpath.isabs(path), ntpath.ismount(path))
    print(repr(ntpath.join(path, "sub", "x.txt")), repr(ntpath.join("D:\\base", path)), repr(ntpath.join("c:\\Base", path)))
for name in ["con", "CON.txt", "com1", "COM¹.log", "comx", "a.", "a ", "a:b", "nul .txt", ".", "x\\aux\\y", "conin$", "ok.txt"]:
    print(name, ntpath.isreserved(name), end="; ")
print()
n = len(sys.argv)
os.environ["TYPHON_NAME"] = f"value{n}"
for text in ["%TYPHON_NAME%\\x", "$TYPHON_NAME/${TYPHON_NAME}", "%%TYPHON_NAME%%", "'%TYPHON_NAME%'%TYPHON_NAME%", "$$x%nothing%", "%open", "${open"]:
    print(ntpath.expandvars(text), end="; ")
print()
os.environ.pop("USERPROFILE", None)
os.environ.pop("HOMEPATH", None)
print(ntpath.expanduser("~\\x"), ntpath.expanduser("x~"))
os.environ["HOMEDRIVE"], os.environ["HOMEPATH"] = "D:", "\\Users\\ann"
print(ntpath.expanduser("~\\x"), ntpath.expanduser("~"))
os.environ["USERPROFILE"] = "C:\\Users\\ann"
os.environ["USERNAME"] = "ann"
print(ntpath.expanduser("~/x"), ntpath.expanduser("~bob\\x"), ntpath.expanduser("~ann"))
os.environ["USERNAME"] = "eve"
print(ntpath.expanduser("~bob\\x"), ntpath.expanduser("~eve\\x"))
print(ntpath.relpath("C:\\a\\b", "c:\\A\\c"), ntpath.relpath("C:\\a", "C:\\a"), ntpath.relpath("c:/x/y", "c:/"))
print(ntpath.commonpath(["C:\\a\\b", "c:/A/c"]), ntpath.commonpath(["a\\.\\b", "a/b/c"]), ntpath.commonprefix(["ab", "ac"]))
for paths in [["C:\\a", "D:\\a"], ["C:\\a", "C:a"], ["\\a", "a"], []]:
    try:
        ntpath.commonpath(paths)
    except ValueError as error:
        print(error)
for path in ["", "D:\\x"]:
    try:
        ntpath.relpath(path, "C:\\")
    except ValueError as error:
        print(error)
print(ntpath.sep, ntpath.altsep, ntpath.pathsep, ntpath.curdir, ntpath.pardir, ntpath.extsep, ntpath.devnull, ntpath.defpath)
print(ntpath.exists(__file__), ntpath.isfile(__file__), ntpath.isdir("."), ntpath.basename("a/b"), ntpath.dirname("a/b"))


def reserved() -> None:
    print(
        ntpath.isreserved("a<b"), ntpath.isreserved("c:/x/a|b.txt"), ntpath.isreserved("a.b"),
        ntpath.isreserved("a\x01"),
    )


reserved()
print(ntpath.realpath("C:\\a\\..\\b"))
try:
    print(ntpath.realpath("C:/a/./b", strict=True))
except FileNotFoundError as error:
    print(error)
