"""Runs a program at a console of its own on Windows, and types for it.

`python3 tests/support/console.py KEYS OUT COMMAND...` types the next line of the file KEYS each time
that the program writes a line with `ready` to the file OUT. There, `^C` stands for that key. What
the program writes to the console goes away. This ends with the program, and with its exit code.
"""

import ctypes
import msvcrt
import os
import subprocess
import sys
import threading
import time
from ctypes import POINTER, Structure, byref, sizeof, wintypes
from pathlib import Path

kernel = ctypes.WinDLL("kernel32", use_last_error=True)

PSEUDO_CONSOLE = 0x20016
EXTENDED = 0x80000
USES_HANDLES = 0x100


class Start(Structure):
    _fields_ = [
        ("size", wintypes.DWORD), ("reserved", wintypes.LPWSTR), ("desktop", wintypes.LPWSTR), ("title", wintypes.LPWSTR),
        ("numbers", wintypes.DWORD * 7), ("flags", wintypes.DWORD), ("show", wintypes.WORD), ("more", wintypes.WORD),
        ("other", ctypes.c_void_p), ("files", wintypes.HANDLE * 3), ("attributes", ctypes.c_void_p),
    ]


class Process(Structure):
    _fields_ = [("process", wintypes.HANDLE), ("thread", wintypes.HANDLE), ("ids", wintypes.DWORD * 2)]


kernel.CreatePseudoConsole.argtypes = [
    wintypes.DWORD, wintypes.HANDLE, wintypes.HANDLE, wintypes.DWORD, POINTER(wintypes.HANDLE),
]
kernel.CreatePseudoConsole.restype = ctypes.HRESULT
kernel.UpdateProcThreadAttribute.argtypes = [
    ctypes.c_void_p, wintypes.DWORD, ctypes.c_size_t, wintypes.HANDLE, ctypes.c_size_t, ctypes.c_void_p, ctypes.c_void_p,
]
kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, POINTER(wintypes.DWORD)]
kernel.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]


def check(result: int) -> None:
    if not result:
        raise ctypes.WinError(ctypes.get_last_error())


def start(command: list[str], console: wintypes.HANDLE) -> wintypes.HANDLE:
    size = ctypes.c_size_t()
    kernel.InitializeProcThreadAttributeList(None, 1, 0, byref(size))
    attributes = ctypes.create_string_buffer(size.value)
    check(kernel.InitializeProcThreadAttributeList(attributes, 1, 0, byref(size)))
    check(kernel.UpdateProcThreadAttribute(attributes, 0, PSEUDO_CONSOLE, console, sizeof(console), None, None))
    # Without files of its own here, the program would get those of this one.
    how = Start(size=sizeof(Start), flags=USES_HANDLES, attributes=ctypes.addressof(attributes))
    found = Process()
    words = ctypes.create_unicode_buffer(subprocess.list2cmdline(command))
    check(kernel.CreateProcessW(None, words, None, None, False, EXTENDED, None, None, byref(how), byref(found)))
    return found.process


def main(keys: Path, out: Path, *command: str) -> int:
    # A program that ignores Ctrl+C passes that on, and nobody knows who started this one.
    check(kernel.SetConsoleCtrlHandler(None, False))
    (source, typing), (shown, screen) = os.pipe(), os.pipe()
    console = wintypes.HANDLE()
    files = [msvcrt.get_osfhandle(file) for file in (source, screen)]
    kernel.CreatePseudoConsole(80 | 25 << 16, *files, 0, byref(console))
    threading.Thread(target=lambda: all(iter(lambda: os.read(shown, 4096), b"")), daemon=True).start()
    process = start(list(command), console)
    lines, end = keys.read_text().splitlines(), time.monotonic() + 60
    while kernel.WaitForSingleObject(process, 50):
        if time.monotonic() > end:
            kernel.TerminateProcess(process, 99)
        if lines and out.exists() and out.read_text().count("ready\n") > len(keys.read_text().splitlines()) - len(lines):
            # The program says it before it starts to wait.
            time.sleep(0.5)
            os.write(typing, (lines.pop(0) + "\r").replace("^C\r", "\x03").replace("^Z", "\x1a").encode())
    code = wintypes.DWORD()
    check(kernel.GetExitCodeProcess(process, byref(code)))
    return code.value


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:]))
