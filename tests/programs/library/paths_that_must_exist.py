"""`os.path.realpath` with all it takes for `strict`, and comparing open files."""

import ntpath
import os
import os.path
import tempfile

print(os.path.ALLOW_MISSING, repr(os.path.ALL_BUT_LAST), ntpath.ALLOW_MISSING is os.path.ALLOW_MISSING)


def resolved(path: str, folder: str) -> list[str]:
    found: list[str] = []
    for strict in (False, True, os.path.ALLOW_MISSING, os.path.ALL_BUT_LAST):
        try:
            text = os.path.realpath(path, strict=strict)
        except OSError as error:
            text = f"{type(error).__name__} {error}"
        # The path of an error has two `\\` for each one of Windows.
        found.append(text.replace("\\\\", "\\").replace(folder, "@"))
    return found


with tempfile.TemporaryDirectory() as made:
    folder = os.path.realpath(made)
    os.mkdir(folder + "/d")
    with open(folder + "/f", "w") as file:
        file.write("text")
    links = {"l": "d", "dead": "nowhere", "deeper": "nowhere/below", "loop": "loop", "slash": "d/", "up": "../x"}
    links["whole"] = folder + "/d"
    for name, target in links.items():
        os.symlink(target, f"{folder}/{name}")
    for first in ["d", "f", *links, "x", "..", ".", ""]:
        for rest in ["", "/", "/x", "/x/y", "/..", "/../f", "/../x", "/x/..", "/../loop", "/."]:
            print(first + rest, resolved(f"{folder}/{first}{rest}", folder))
    with open(folder + "/f") as one, open(folder + "/f") as same, open(__file__) as other:
        print(os.path.sameopenfile(one.fileno(), same.fileno()), os.path.sameopenfile(one.fileno(), other.fileno()))
        details = os.fstat(one.fileno())
        print(os.path.samestat(os.stat(folder + "/f"), details), os.path.samestat(os.stat(folder), details))
