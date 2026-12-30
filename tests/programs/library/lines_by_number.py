import linecache
import os
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.txt")
    with open(path, "w") as file:
        file.write("one\ntwo\nthree")
    print([linecache.getline(path, number) for number in range(-1, 5)])
    with open(path, "w") as file:
        file.write("changed\n")
    print(repr(linecache.getline(path, 1)))
    linecache.checkcache(path)
    print(repr(linecache.getline(path, 1)), linecache.getlines(path))
    linecache.clearcache()
    print(linecache.getlines(os.path.join(folder, "missing")), repr(linecache.getline("missing", 1)))
    open(path, "w").close()
    linecache.checkcache()
    print(linecache.getlines(path))
print(linecache.getline(__file__, 1), end="")
