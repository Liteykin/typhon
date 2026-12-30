# Only on Unix: it uses `clock_gettime`, and formats that Windows refuses.
"""Dates and times as the system's own functions tell them, also in a time zone that the program sets."""

import calendar
import os
import sys
import time
from datetime import date, datetime, timedelta, timezone

start = time.gmtime(0)
print(start, start.tm_zone, start.tm_gmtoff, len(start), start[:6], start.tm_year, start[0], start == (1970, 1, 1, 0, 0, 0, 3, 1, 0))
here = time.localtime(1e9)
print(here, here.tm_zone, here.tm_gmtoff, time.mktime(here), time.ctime(0), time.asctime(start), here > start, max(here, start) is here)
year, month, day, *rest = here
print(year, month, day, rest, datetime(*here[:6]), hash(start) == hash(time.gmtime(0)), list(start), calendar.timegm(here))
print(time.strftime("%Y-%m-%d %H:%M:%S %Z %z %j %U %W %V %G %c|%x|%X|%p|%I|%y|%%|%e|%-d", here), time.strftime("%A %B %a %b", start))
print(time.strftime("%Y %A %j", (2024, 5, 6, 0, 0, 0, 0, 0, 0)), time.asctime((2024, 5, 6, 1, 2, 3, 0, 0, 0)), time.strftime("ü %d", start))
print(time.strptime("2024-01-02 03:04:05", "%Y-%m-%d %H:%M:%S"), time.strptime("Tue Jan  2 03:04:05 2024").tm_yday)
print(time.strptime("30 Nov 00", "%d %b %y"), time.strptime("+01:30", "%z").tm_gmtoff, time.strptime("12:30 PM", "%I:%M %p")[3:5])
print(time.struct_time((2024, 1, 2, 3, 4, 5, 6, 7, 0)), time.mktime((2024, 1, 45, 25, 61, 0, 0, 0, -1)), time.mktime((2023, 14, 1, 0, 0, 0, 0, 0, 0)))
print(time.tzname, time.timezone, time.altzone, time.daylight, (time.mktime(time.localtime()) - time.time()) < 1)
print(time.clock_gettime(time.CLOCK_MONOTONIC) > 0, time.clock_gettime_ns(time.CLOCK_REALTIME) // 10**12 == time.time_ns() // 10**12)
print(time.clock_gettime(time.CLOCK_PROCESS_CPUTIME_ID) > 0, time.clock_getres(time.CLOCK_MONOTONIC) < 1)

# The same from a `datetime`.
moment = datetime(2024, 2, 29, 12, 30, 15)
print(moment.timetuple(), date(2024, 12, 31).timetuple(), time.strftime("%Y/%m/%d", moment.timetuple()), calendar.timegm(moment.timetuple()))
there = moment.replace(tzinfo=timezone(timedelta(hours=-5)))
print(there.utctimetuple(), there.timetuple(), time.mktime(moment.timetuple()) == moment.timestamp())


def problem(number: int) -> None:
    try:
        match number:
            case 0:
                print(time.strptime("x", "%Y"))
            case 1:
                print(time.strptime("2023-02-29", "%Y-%m-%d"))
            case 2:
                print(time.strptime("2024 x", "%Y"))
            case 3:
                print(time.strptime("1", "%q"))
            case 4:
                print(time.strftime("%d", (2024, 1, 32, 0, 0, 0, 0, 1, 0)))
            case 5:
                print(time.asctime((2024, 13, 1, 0, 0, 0, 0, 1, 0)))
            case 6:
                print(time.strftime("%Y", (2024, 1)))
            case 7:
                print(time.struct_time((1, 2)))
            case 8:
                print(time.gmtime(float("nan")))
            case 9:
                print(time.localtime(1e20))
            case 10:
                print(time.mktime((1, 2)))
            case _:
                print(time.clock_gettime(99))
    except (ValueError, TypeError, OverflowError, OSError) as error:
        print(number, type(error).__name__, error)


for number in range(11 + len(sys.argv)):
    problem(number)


def directives() -> None:
    for count in (8, 9, 12):
        try:
            print(time.struct_time(list(range(count))))
        except TypeError as error:
            print(error)
    for text, format in (
        ("2024 \u02bc 05", "%Y ' %m"), ("2024 ' 05", "%Y ' %m"), ("2024  05", "%Y%n%m"), ("5 01 2024", "%-d %m %Y"),
        ("+01:0030 2024", "%:z %Y"), ("2024 +01:00:30", "%Y %:z"),
        ("2024 +01:0030", "%Y %:z"), ("2024 3 1", "%Y %V %u"),
        ("2024 3", "%G %V"), ("3 1", "%V %u"), ("2024 60", "%Y %j"), ("2024 1 1", "%Y %U %w"),
    ):
        try:
            print(datetime.strptime(text, format))
        except ValueError as error:
            print(error)
    print(time.asctime(time.gmtime(0)), len(time.asctime()) == 24)
    for name in ("time", "monotonic", "perf_counter", "process_time", "thread_time"):
        print(name, time.get_clock_info(name).adjustable, time.get_clock_info(name).monotonic)
    try:
        time.get_clock_info("sun")
    except ValueError as error:
        print(error)


directives()


def zones_by_name() -> None:
    os.environ["TZ"] = "CET-1CEST,M3.5.0,M10.5.0/3"
    time.tzset()
    winter, summer = (2024, 1, 5, 1, 2, 3, 4, 5, 0), (2024, 7, 5, 1, 2, 3, 4, 5, 1)
    print(time.strftime("%Z", winter), time.strftime("%Z", summer), time.strftime("%Z %z", time.localtime(0)))
    print(time.strftime("%z", time.gmtime(0)), time.strftime("%Z", time.gmtime(0)))


zones_by_name()
