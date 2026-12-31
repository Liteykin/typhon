"""Files by their numbers, and processes."""

import errno
import os
import tempfile

folder = tempfile.mkdtemp()
path = folder + "/a.txt"
file = os.open(path, os.O_RDWR | os.O_CREAT | os.O_TRUNC, 0o644)
print(os.write(file, b"hello world"), os.lseek(file, 0, os.SEEK_SET), os.read(file, 5), os.read(file, 100), os.read(file, 1))
os.fsync(file)
os.ftruncate(file, 3)
print(os.isatty(file), os.get_inheritable(file))
os.set_inheritable(file, True)
print(os.get_inheritable(file))
other = os.dup(file)
os.close(file)
print(os.lseek(other, 0, os.SEEK_END))
os.close(other)
os.truncate(path, 1)
print(open(path).read())


# Windows has `\\` in its paths, of which a `repr` makes two each time.
def shown(text: str) -> str:
    while "\\\\" in text:
        text = text.replace("\\\\", "\\")
    return text.replace(folder, "FOLDER")


for act in (
    lambda: os.close(999), lambda: print(os.read(999, 3)), lambda: print(os.open(folder + "/none", os.O_RDONLY)),
    lambda: print(os.open("a\0b", os.O_RDONLY)), lambda: os.kill(99999999, 0), lambda: print(os.waitpid(-1, 0)),
    lambda: print(os.write(999, b"")), lambda: print(os.read(0, -1)), lambda: print(os.lseek(999, 0, 0)),
    lambda: print(os.open(folder, os.O_WRONLY)), lambda: print(os.open(path + "/b", os.O_WRONLY)),
    lambda: print(os.open(path, os.O_CREAT | os.O_EXCL)),
):
    try:
        act()
    except OSError as error:
        print(type(error).__name__, shown(str(error)), error.errno, error.strerror, shown(repr(error)))
    except ValueError as error:
        print(error)
r, w = os.pipe()
print(os.get_inheritable(r))
os.close(w)
os.close(r)
print(os.strerror(2), errno.errorcode[errno.EAGAIN])
print(os.get_exec_path({"PATH": f"a{os.pathsep}b"}), os.get_exec_path() == os.environ["PATH"].split(os.pathsep))
os.renames(path, folder + "/x/y/b.txt")
print(os.listdir(folder))
os.renames(folder + "/x/y/b.txt", folder + "/b.txt")
print(sorted(os.listdir(folder)))
try:
    os.close(-1)
except os.error as error:
    print("os.error", error)
