# Only on Unix: `os` only has these ways to read and write there
"""Reading and writing at places, several parts at once, locks, and other things with open files."""

import os
import socket
import sys
import tempfile

folder = tempfile.mkdtemp()
path = os.path.join(folder, "data")
file = os.open(path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
print(os.pwrite(file, b"hello world", 0), os.pwrite(file, bytearray(b"W"), 6), os.pread(file, 5, 6), os.pread(file, 9, 50))
print(os.writev(file, [b"HE", b"", b"LLO"]), os.pwritev(file, [bytearray(b"!"), bytearray(b"?")], 11))
first, second = bytearray(4), bytearray(100)
print(os.readv(file, [first, second]), first, second[:6])
print(os.preadv(file, [first, bytearray(1)], 1), first)
room = bytearray(b"......")
os.lseek(file, 0, os.SEEK_SET)
print(os.readinto(file, room), room, os.readinto(file, bytearray()))
os.lseek(file, 10, os.SEEK_SET)
print(os.readinto(file, room), room, os.readinto(file, room))

os.fchmod(file, 0o640)
os.fchown(file, os.getuid(), -1)
print(oct(os.fstat(file).st_mode), os.get_blocking(file))
os.set_blocking(file, False)
print(os.get_blocking(file))
os.set_blocking(file, True)
print(os.get_blocking(file), os.device_encoding(file))
os.lseek(file, 0, os.SEEK_SET)
print(os.lockf(file, os.F_LOCK, 5), os.lockf(file, os.F_TEST, 0), os.lockf(file, os.F_ULOCK, 5))
if (process := os.fork()) == 0:
    os.lseek(file, 0, os.SEEK_SET)
    os.lockf(file, os.F_TLOCK, 1)
    os._exit(7)
print(os.waitstatus_to_exitcode(os.waitpid(process, 0)[1]))

here, there = socket.socketpair()
print(os.sendfile(here.fileno(), file, 2, 5), there.recv(20))
here.close()
there.close()

# On a Mac, it depends on the system for which Python was built whether it has this one.
if sys.platform == "linux":
    for flags in (0, os.O_CLOEXEC, os.O_NONBLOCK, os.O_CLOEXEC | os.O_NONBLOCK):
        ends = os.pipe2(flags)
        print([os.get_inheritable(end) for end in ends], [os.get_blocking(end) for end in ends])
        os.closerange(min(ends), max(ends) + 1)

master, slave = os.openpty()
print(os.device_encoding(slave), os.ctermid())
os.close(master)
os.close(slave)

before = os.getcwd()
place = os.open(folder, os.O_RDONLY | os.O_DIRECTORY)
os.fchdir(place)
print(os.listdir(), os.getcwdb() == os.getcwd().encode(), os.path.samefile(".", folder))
os.chdir(before)
os.makedirs(os.path.join(folder, "a", "b"))
for name in ("one", "two"):
    os.close(os.open(os.path.join(folder, "a", name), os.O_CREAT | os.O_WRONLY | os.O_SYNC))
os.symlink("a", os.path.join(folder, "link"))
for topdown in (True, False):
    for here_, folders, files, number in os.fwalk(folder, topdown):
        print(os.path.relpath(here_, folder), sorted(folders), sorted(files), os.fstat(number) == os.stat(here_))
print(len(list(os.fwalk(folder, follow_symlinks=True))), sum(1 for _ in os.walk(folder)))
problems: list[OSError] = []
print(list(os.walk(os.path.join(folder, "none"), onerror=problems.append)), [error.errno for error in problems])
print(list(os.walk(os.path.join(folder, "none"), True, lambda error: print("problem", error.errno))))
os.close(place)
os.close(file)


def fails(what: int) -> None:
    try:
        if what == 0:
            os.fchdir(999)
        elif what == 1:
            os.pread(0, -1, 0)
        elif what == 2:
            os.readv(0, [])
        elif what == 3:
            os.writev(1, [b""] * 1025)
        elif what == 4:
            os.lockf(999, os.F_LOCK, 1)
        elif what == 5:
            os.pwrite(999, b"a", 0)
        elif what == 6:
            os.chroot(os.path.join("nothing", "here"))
        elif what == 7:
            os.fchmod(999, 0)
        elif what == 8:
            os.get_blocking(999)
        elif what == 9:
            os.tcgetpgrp(999)
        elif what == 10:
            os.login_tty(999)
        else:
            os.chroot("a\0b")
    except (OSError, ValueError) as error:
        print(what, type(error).__name__, error)


for what in range(12):
    fails(what)
print(os.major(os.makedev(3, 259)), os.minor(os.makedev(3, 259)), os.NODEV, len(sys.argv))
