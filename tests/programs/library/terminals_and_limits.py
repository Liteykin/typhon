# Only on Unix: it uses `fcntl`, `termios` and `resource`.
import fcntl
import grp
import os
import pwd
import resource
import struct
import sys
import tempfile
import termios
import tty

# A terminal that only this program has.
master, slave = os.openpty()
print(os.isatty(slave), os.ttyname(slave) == os.ptsname(master))
termios.tcsetwinsize(slave, (30, 100))
print(termios.tcgetwinsize(slave), os.get_terminal_size(slave), struct.unpack("HHHH", fcntl.ioctl(slave, termios.TIOCGWINSZ, bytes(8))))
old = termios.tcgetattr(slave)
print(old[:4], old[4] == termios.B9600 or old[4] > 0, len(old[6]), old[6][termios.VINTR], old[6][termios.VEOF])
new = termios.tcgetattr(slave)
new[3] = new[3] & ~termios.ECHO
termios.tcsetattr(slave, termios.TCSANOW, new)
print(termios.tcgetattr(slave)[3] == old[3] & ~termios.ECHO, termios.tcgetattr(slave) == old)
termios.tcsetattr(slave, termios.TCSADRAIN, old)
print(termios.tcgetattr(slave) == old)
print(tty.setcbreak(slave) == old, termios.tcgetattr(slave)[3] & (termios.ICANON | termios.ECHO), termios.tcgetattr(slave)[6][termios.VMIN])
os.write(master, b"k")
print(os.read(slave, 5))
tty.setraw(slave)
mode = termios.tcgetattr(slave)
print(mode[1] & termios.OPOST, mode[3] & termios.ISIG, mode[2] & termios.CSIZE == termios.CS8, mode[6][termios.VTIME])
os.write(slave, b"a\n")
print(os.read(master, 10))
termios.tcflush(slave, termios.TCIOFLUSH)
for number in (99, 98):
    try:
        print(termios.tcgetattr(number) if number == 99 else termios.tcgetwinsize(number))
    except termios.error as error:
        print(error, repr(error), error.args[0])

# Users and groups.
# Some computers don't always give the same shell for this user.
root = pwd.getpwuid(0)
print(str(root).split(", pw_shell")[0], root.pw_shell != "")
print(root[:6], root.pw_name, root[2], pwd.getpwnam("root")[:6] == root[:6], len(pwd.getpwall()) > 1, pwd.getpwuid(os.getuid()).pw_uid == os.getuid())
print(grp.getgrgid(0), grp.getgrnam(grp.getgrgid(0).gr_name).gr_gid, len(grp.getgrall()) > 1)
for what in ("user", "group", "number", "group number"):
    try:
        match what:
            case "user":
                print(pwd.getpwnam("nobody here"))
            case "group":
                print(grp.getgrnam("nobody here"))
            case "number":
                print(pwd.getpwuid(12345678))
            case _:
                print(grp.getgrgid(12345678))
    except KeyError as error:
        print(error)

# Limits.
soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
resource.setrlimit(resource.RLIMIT_NOFILE, (128, hard))
print(resource.getrlimit(resource.RLIMIT_NOFILE)[0], soft >= 128, resource.getpagesize() in (4096, 16384))
used = resource.getrusage(resource.RUSAGE_SELF)
print(used.ru_utime >= 0, used.ru_maxrss > 1000, len(used), used[0] == used.ru_utime, resource.getrusage(resource.RUSAGE_CHILDREN).ru_stime >= 0)
for number in range(2 + len(sys.argv)):
    try:
        if number == 0:
            resource.getrlimit(99)
        elif number == 1:
            resource.getrusage(9)
        else:
            resource.setrlimit(resource.RLIMIT_NOFILE, (200, 100))
    except ValueError as error:
        print(error)

# Files.
print(fcntl.fcntl(slave, fcntl.F_GETFD), fcntl.fcntl(slave, fcntl.F_SETFD, 0), fcntl.fcntl(slave, fcntl.F_GETFD))
flags = fcntl.fcntl(slave, fcntl.F_GETFL)
fcntl.fcntl(slave, fcntl.F_SETFL, flags | os.O_NONBLOCK)
try:
    os.read(slave, 1)
except BlockingIOError as error:
    print(type(error).__name__)
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "lock")
    with open(path, "w") as file, open(path, "w") as other:
        fcntl.flock(file, fcntl.LOCK_EX)
        try:
            fcntl.flock(other.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            print("locked", type(error).__name__)
        fcntl.flock(file, fcntl.LOCK_UN)
        fcntl.flock(other, fcntl.LOCK_SH)
        fcntl.flock(other, fcntl.LOCK_UN)
        fcntl.lockf(file, fcntl.LOCK_EX | fcntl.LOCK_NB, 10, 5)
        fcntl.lockf(file, fcntl.LOCK_UN)
for what in ("fcntl", "flock", "ioctl", "lockf"):
    try:
        if what == "fcntl":
            fcntl.fcntl(99, fcntl.F_GETFD)
        elif what == "flock":
            fcntl.flock(99, fcntl.LOCK_EX)
        elif what == "ioctl":
            fcntl.ioctl(99, termios.TIOCGWINSZ, b"12")
        else:
            fcntl.lockf(1, 0)
    except (OSError, ValueError) as error:
        print(type(error).__name__, error)
