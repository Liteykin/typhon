# Only on Windows: Python on other systems has none of these names.
"""What `sys`, `platform`, `os`, `stat`, `time` and `msvcrt` say about Windows."""

import errno
import getpass
import msvcrt
import os
import platform
import shutil
import signal
import stat
import sys
import tempfile
import time
from datetime import datetime, timezone

version = sys.getwindowsversion()
print(version, version.major, version[2], len(version), version.product_type, version.suite_mask)
print(version.service_pack_major, version.service_pack_minor, version.platform_version)
print(sys.platform, sys.winver, sys.platlibdir, os.name, os.sep, os.altsep, repr(os.linesep), os.devnull)
print(platform.uname(), platform.processor(), platform.architecture(), platform.platform(), platform.platform(terse=True))
print(platform.win32_ver(), platform.win32_edition(), platform.win32_is_iot(), platform.libc_ver(), platform.mac_ver())
print(getpass.getuser(), os.getlogin(), os.cpu_count(), os.path.expanduser("~"), os.path.expandvars("%SYSTEMROOT%\\x"))
print(shutil.which("cmd"), shutil.which("cmd.exe"), shutil.which("none"), shutil.which("C:\\Windows\\System32\\cmd"))
print(stat.IO_REPARSE_TAG_SYMLINK, stat.IO_REPARSE_TAG_MOUNT_POINT, stat.IO_REPARSE_TAG_APPEXECLINK, sorted(signal.valid_signals()))

for name in ("monotonic", "perf_counter", "time", "process_time", "thread_time"):
    print(name, time.get_clock_info(name))
print(time.tzname, time.timezone, time.altzone, time.daylight)
print(time.strftime("%a %A %b %B %c %d %H %I %j %m %M %p %S %U %w %W %x %X %y %Y %z %Z %%|%C|%D|%e|%F|%g|%G|%h", time.gmtime(0)))
print(time.strftime("%r|%R|%T|%u|%V|%#d|%#j|%#m|%#Y", time.localtime(10**9)), time.localtime(10**9), time.localtime(-1))
print(datetime(2024, 2, 3, 4, 5, 6, tzinfo=timezone.utc).strftime("%c|%x|%X|%d|%#d|%Z"))


def problem(number: int) -> None:
    match number:
        case 0:
            print(time.strftime("%s", time.gmtime(0)))
        case 1:
            print(time.strftime("%-d", time.gmtime(0)))
        case 2:
            print(time.strftime("%Y", (0, 1, 1, 0, 0, 0, 0, 1, 0)))
        case 3:
            print(time.localtime(1e11))
        case 4:
            print(time.mktime((1969, 1, 1, 0, 0, 0, 0, 0, 0)))
        case 5:
            print(datetime(2024, 1, 2).strftime("%k"))
        case 6:
            os.rmdir("none")
        case 7:
            os.listdir("none")
        case 8:
            msvcrt.setmode(99, os.O_BINARY)
        case 9:
            print(msvcrt.get_osfhandle(99))
        case 10:
            os.kill(99999999, signal.SIGTERM)
        case 11:
            msvcrt.putch(b"ab")
        case _:
            open("none/none")


for number in range(13):
    try:
        problem(number)
    except OSError as error:
        print(number, type(error).__name__, error, error.errno, error.winerror, error.strerror, error.filename)
    except (ValueError, OverflowError, TypeError) as error:
        print(number, type(error).__name__, error)

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "a.txt")
    file = os.open(path, os.O_RDWR | os.O_CREAT | os.O_TEXT)
    print(os.write(file, b"one\ntwo\n"), msvcrt.setmode(file, os.O_BINARY) == os.O_TEXT, os.lseek(file, 0, 0), os.read(file, 99))
    msvcrt.locking(file, msvcrt.LK_NBLCK, 5)
    msvcrt.locking(file, msvcrt.LK_UNLCK, 5)
    print(msvcrt.get_osfhandle(file) > 0, msvcrt.heapmin(), msvcrt.LK_LOCK, msvcrt.LK_RLCK, msvcrt.LK_NBRLCK)
    os.close(file)
    os.chmod(path, stat.S_IREAD)
    print(oct(os.stat(path).st_mode), os.access(path, os.W_OK), os.access(path, os.R_OK))
    try:
        os.remove(path)
    except PermissionError as error:
        print(str(error).replace(repr(folder)[1:-1], "FOLDER"), error.errno, error.winerror)
    os.chmod(path, stat.S_IWRITE)
    with tempfile.NamedTemporaryFile(dir=folder) as held:
        print(held.write(b"x"), len(os.listdir(folder)))
        try:
            open(held.name)
        except PermissionError as error:
            print(error.errno, error.winerror, error.strerror)
    with tempfile.TemporaryFile("w+", dir=folder) as other:
        print(other.write("a\nb\n"), other.seek(0), repr(other.read()), len(os.listdir(folder)))
    print(os.listdir(folder))
print(msvcrt.SetErrorMode(msvcrt.SEM_FAILCRITICALERRORS) == msvcrt.GetErrorMode(), msvcrt.GetErrorMode())
print(errno.WSAECONNREFUSED, errno.errorcode[10061], errno.ENOTEMPTY, os.strerror(41), os.strerror(10061))
