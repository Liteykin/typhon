"""Files by their numbers, and processes."""

import errno
import os
import sys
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
for act in (
    lambda: os.close(999), lambda: print(os.read(999, 3)), lambda: print(os.open(folder + "/none", os.O_RDONLY)),
    lambda: print(os.open("a\0b", os.O_RDONLY)), lambda: os.kill(99999999, 0), lambda: print(os.waitpid(-1, 0)),
    lambda: print(os.write(999, b"")), lambda: print(os.read(0, -1)), lambda: print(os.lseek(999, 0, 0)),
    lambda: print(os.open(folder, os.O_WRONLY)), lambda: print(os.open(path + "/b", os.O_WRONLY)),
    lambda: print(os.open(path, os.O_CREAT | os.O_EXCL)), lambda: print(os.ttyname(999)),
):
    try:
        act()
    except OSError as error:
        print(type(error).__name__, str(error).replace(folder, "FOLDER"), error.errno, error.strerror, repr(error))
    except ValueError as error:
        print(error)
r, w = os.pipe()
print(os.get_inheritable(r))
sys.stdout.flush()
child = os.fork()
if child == 0:
    os.close(r)
    os.write(w, b"from the child " + str(os.getppid() != 1).encode())
    os._exit(7)
os.close(w)
print(os.read(r, 100), os.read(r, 100))
pid, status = os.waitpid(child, 0)
print(pid == child, status, os.WIFEXITED(status), os.WEXITSTATUS(status), os.waitstatus_to_exitcode(status))
child = os.fork()
if child == 0:
    os.kill(os.getpid(), 9)
pid, status = os.wait()
print(pid == child, status, os.WIFSIGNALED(status), os.WTERMSIG(status), os.waitstatus_to_exitcode(status))
print(os.system("exit 3"), os.system("true"))
print(os.strerror(2), errno.errorcode[errno.EAGAIN], os.getuid() == os.geteuid(), os.getgid() == os.getegid())
print(os.umask(0o22), os.umask(0o22), os.uname(), os.uname().sysname, os.getpgid(0) == os.getpgrp())
print(os.get_exec_path({"PATH": "a:b"}), os.get_exec_path() == os.environ["PATH"].split(":"))
try:
    os.nice(0)
except PermissionError:
    print("macOS refuses this if the priority is very low", file=sys.stderr)
os.renames(path, folder + "/x/y/b.txt")
print(os.listdir(folder))
os.renames(folder + "/x/y/b.txt", folder + "/b.txt")
print(sorted(os.listdir(folder)))
try:
    os.close(-1)
except os.error as error:
    print("os.error", error)
