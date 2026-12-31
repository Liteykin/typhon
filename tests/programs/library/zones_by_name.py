# Only on Unix: Windows has no files with time zones.
"""zoneinfo: zones of the system, changes of the clock, and files that say something else."""

import io
import struct
import zoneinfo
from datetime import datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

berlin = ZoneInfo("Europe/Berlin")
print(berlin, repr(berlin), berlin.key, berlin is ZoneInfo("Europe/Berlin"), berlin is ZoneInfo.no_cache("Europe/Berlin"))
print(datetime(2024, 7, 1, 12, tzinfo=berlin), datetime(2024, 7, 1, 12, tzinfo=berlin).tzname())
print(repr(datetime(2024, 1, 1, tzinfo=berlin)), time(9, 30, tzinfo=berlin), time(9, 30, tzinfo=ZoneInfo("UTC")))

names = ("Europe/Berlin", "America/New_York", "Europe/Dublin", "Australia/Lord_Howe", "Asia/Tokyo", "Asia/Kathmandu",
         "America/Sao_Paulo", "Africa/Casablanca", "Pacific/Apia", "Antarctica/Troll", "Etc/GMT+5", "UTC")
for name in names:
    zone = ZoneInfo(name)
    for year in (1880, 1916, 1945, 1978, 1996, 2011, 2024, 2037, 2038, 2100, 2399):
        last = ""
        at = datetime(year, 1, 1, tzinfo=timezone.utc)
        for _ in range(366 * 2):
            here = at.astimezone(zone)
            shown = f"{here.utcoffset()} {here.dst()} {here.tzname()}"
            if shown != last:
                last = shown
                print(name, at, here, shown, here.astimezone(timezone.utc) == at)
            at += timedelta(hours=12)

# The hour that a clock skips, and the one that it shows twice.
for zone in (berlin, ZoneInfo("America/New_York"), ZoneInfo("Australia/Lord_Howe"), ZoneInfo("Europe/Dublin")):
    for year in (1990, 2024, 2050):
        for month in (3, 4, 10, 11):
            at = datetime(year, month, 1)
            while at.month == month:
                first, second = at.replace(tzinfo=zone), at.replace(tzinfo=zone, fold=1)
                if first.utcoffset() != second.utcoffset():
                    print(first, second, first.dst(), second.tzname(), first.timestamp(), second.timestamp())
                at += timedelta(minutes=30)

for key in ("/etc/x", "../x", "a/../b", "Nowhere", "", "Europe", "Europe/", "Europe//Berlin", "./UTC", "."):
    try:
        print(ZoneInfo(key))
    except ZoneInfoNotFoundError as error:
        print("not found", error, isinstance(error, KeyError))
    except ValueError as error:
        print(error)

ZoneInfo.clear_cache(only_keys=["Europe/Berlin", "Nowhere"])
print(berlin is ZoneInfo("Europe/Berlin"), berlin == ZoneInfo("Europe/Berlin"))
ZoneInfo.clear_cache()

folders = zoneinfo.TZPATH
print(folders)
try:
    zoneinfo.reset_tzpath(["here", "/there", "or/here"])
except ValueError as error:
    print(error)
zoneinfo.reset_tzpath(["/nowhere"])
print(zoneinfo.TZPATH, zoneinfo.available_timezones())
try:
    ZoneInfo("Europe/Berlin")
except ZoneInfoNotFoundError as error:
    print(error)
zoneinfo.reset_tzpath()
found = zoneinfo.available_timezones()
print(zoneinfo.TZPATH == folders, "Europe/Berlin" in found, "posixrules" in found, len(found) > 400)


def part(size: int, moments: list[int], kinds: list[int], types: list[tuple[int, int, int]], letters: bytes) -> bytes:
    data = b"TZif2" + bytes(15) + struct.pack(">6l", 0, 0, 0, len(moments), len(types), len(letters))
    for moment in moments:
        data += moment.to_bytes(size, "big", signed=True)
    data += bytes(kinds)
    for offset, is_summer, name in types:
        data += struct.pack(">lbb", offset, is_summer, name)
    return data + letters


def made(rule: bytes, moments: list[int], kinds: list[int], types: list[tuple[int, int, int]]) -> bytes:
    first = part(4, [], [], [(0, 0, 0)], b"X\0")
    return first + part(8, moments, kinds, types, b"AAA\0BBBB\0") + b"\n" + rule + b"\n"


def show(title: object, data: bytes) -> None:
    try:
        zone = ZoneInfo.from_file(io.BytesIO(data), "Made/Up")
        days = [datetime(2024, month, 28, tzinfo=zone) for month in (1, 3, 7, 10, 12)]
        print(title, zone, repr(zone), zone.utcoffset(None), [str(day.utcoffset()) for day in days],
              [str(day.dst()) for day in days], [day.tzname() for day in days])
    except (ValueError, AssertionError, struct.error) as error:
        print(title, type(error).__name__, error)


rules = [
    b"", b"UTC0", b"UTC", b"AB0", b"CET-1CEST", b"CET-1CEST,M3.5.0,M10.5.0/3", b"<+03>-3", b"<+0>3", b"<>3",
    b"CET-1CEST,M3.5.0", b"CET-1CEST,M3.5.0,", b"CET-1CEST,M13.5.0,M10.5.0", b"CET-1CEST,M3.6.0,M10.5.0",
    b"CET-1CEST,M3.5.7,M10.5.0", b"CET-1CEST,J0,M10.5.0", b"CET-1CEST,J366,M10.5.0", b"CET-1CEST,J1,365",
    b"CET-1CEST,J60,J300", b"CET-1CEST,59,299/-1", b"CET-1CEST,0,366", b"CET-1CEST,M3.5.0/168,M10.5.0",
    b"CET-1CEST,M3.5.0/167:59:59,M10.5.0/-167", b"CET25", b"CET24:59:59", b"CET1:60", b"CET1:5", b"CET+1:05x",
    b"CET-1CEST-2:30,M3.5.0,M10.5.0", b"C1ET3", b"CET 3", b"CET-1CEST ,M3.5.0,M10.5.0", b"CET-1CEST,M3.5,M10.5.0",
    b"CET-1CEST,X3.5,M10.5.0", b"<A B>3", b"CET-1<CE,M3.5.0,M10.5.0", b"CET001", b"CET-1CEST,M03.5.0,M10.5.0",
    b"CET168", b"cet-1", b"CET-1CEST,M3.5.0,M10.5.0,M3.5.0", b"CET-", b"IST-1GMT0,M10.5.0,M3.5.0/1",
    b"NZST-12NZDT,M9.5.0,M4.1.0/3", b"A1B,M12.5.6/24,M1.1.1/-24:30:15",
]
for rule in rules:
    show(rule, made(rule, [], [], [(3600, 0, 0)]))
show("two", made(b"", [], [], [(0, 0, 0), (1, 1, 4)]))
show("turns", made(b"", [0, 1_710_000_000, 1_720_000_000], [0, 1, 0], [(3600, 0, 0), (9000, 1, 4)]))
show("summer only", made(b"", [0], [0], [(3600, 1, 4)]))
show("no kinds", made(b"", [], [], []))
show("far", made(b"", [], [], [(90000, 0, 0)]))
show("wrong kind", made(b"", [0], [3], [(0, 0, 0)]))
show("nothing", b"")
show("other", b"abcdefgh" * 10)
whole = made(b"CET-1", [5], [0], [(3600, 0, 0)])
for size in (4, 5, 60, 96, 100, 104, 105, 109, 115, len(whole) - 3, len(whole)):
    show(size, whole[:size])

with open(folders[0] + "/Europe/Paris", "rb") as file:
    print(datetime(2020, 5, 5, tzinfo=ZoneInfo.from_file(file, key="Paris")).isoformat())
