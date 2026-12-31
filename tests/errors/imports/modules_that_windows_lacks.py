# Only on Windows: the other systems have all of these modules.
"""Modules of Python that aren't there on Windows yet, and those that Python only has on Unix."""
import antigravity
import calendar
import curses.ascii
import fcntl
import mmap
import os
import socket
from locale import getlocale
from logging.handlers import SysLogHandler
from select import select
from webbrowser import open_new

memory = mmap.mmap(-1, 10)
memory[:3] = b"abc"
sender = socket.create_connection(("localhost", 80))
fcntl.flock(sender.fileno(), fcntl.LOCK_EX)
print(calendar.LocaleTextCalendar().formatmonth(2026, 12))
os.execv("a.exe", ["a.exe"])
print(os.times())
os.startfile("a.txt")
