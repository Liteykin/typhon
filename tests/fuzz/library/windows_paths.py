"""Random paths for the functions of `ntpath`."""

import ntpath
import random
import sys

random.seed(int(sys.argv[1]))
PARTS = ["\\", "/", "\\\\", "//", ":", ".", "..", "a", "B", "C:", "c:", "Ab.txt", " ", "?", "\\\\?\\UNC\\", "\\\\.\\", "srv", "x.", "é"]
WORDS = PARTS + ["%", "$", "{", "}", "'", "HOME", "${HOME}", "%HOME%", "$HOME", "-", "~", "CON", "nul", "COM1", "LPT²", "\t", "*"]


def text(parts: list[str]) -> str:
    return "".join(random.choices(parts, k=random.randrange(8)))


for _ in range(3000):
    path, other, third, words = text(PARTS), text(PARTS), text(PARTS), text(WORDS)
    print(repr(path), repr(other), repr(third), repr(words))
    print(ntpath.splitroot(path), ntpath.splitdrive(path), ntpath.split(path), ntpath.splitext(path), ntpath.isabs(path))
    print(repr(ntpath.join(path, other)), repr(ntpath.join(path, other, third)), repr(ntpath.join(path)))
    print(repr(ntpath.normpath(path)), repr(ntpath.normcase(path)), ntpath.basename(path), ntpath.dirname(path))
    print(repr(ntpath.abspath(path)), repr(ntpath.realpath(path)), ntpath.ismount(path))
    print(ntpath.isreserved(words), repr(ntpath.expandvars(words)), ntpath.isreserved(path))
    for paths in ([path, other], [path, path + third], [path, other, third], [path]):
        try:
            print(repr(ntpath.commonpath(paths)))
        except ValueError as error:
            print(error)
    try:
        print(repr(ntpath.relpath(path, other)), repr(ntpath.relpath(path + third, path)))
    except ValueError as error:
        print(error)
