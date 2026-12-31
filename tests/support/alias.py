"""Makes files like those that start apps of the store of Windows: `python3 tests/support/alias.py FILE...`

Such a file has no content, only a mark for the system. So it can't be opened, and it is no link either.
"""

import ctypes
import os
import struct
import sys
from ctypes import byref, wintypes

SET_MARK, IS_ALIAS = 0x900A4, 0x8000001B
WRITES, SHARED, OPEN, AS_IT_IS = 0x40000000, 7, 3, 0x02200000

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.CreateFileW.restype = wintypes.HANDLE
kernel.DeviceIoControl.argtypes = [
    wintypes.HANDLE, wintypes.DWORD, ctypes.c_char_p, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD,
    ctypes.POINTER(wintypes.DWORD), ctypes.c_void_p,
]
kernel.CloseHandle.argtypes = [wintypes.HANDLE]

for path in sys.argv[1:]:
    open(path, "xb").close()
    file = kernel.CreateFileW(path, WRITES, SHARED, None, OPEN, AS_IT_IS, None)
    data = struct.pack("<I", 3) + "Package\0Package!App\0C:\\none.exe\0000\0".encode("utf-16-le")
    mark = struct.pack("<IHH", IS_ALIAS, len(data), 0) + data
    if not kernel.DeviceIoControl(file, SET_MARK, mark, len(mark), None, 0, byref(wintypes.DWORD()), None):
        raise ctypes.WinError(ctypes.get_last_error())
    kernel.CloseHandle(file)
    assert os.lstat(path).st_reparse_tag == IS_ALIAS
