"""`date`, `time`, `datetime`, `timedelta` and `timezone`: arithmetic, formats and parsing."""

from datetime import date, datetime, time, timedelta, timezone, UTC, MINYEAR, MAXYEAR
import datetime as dt

for year in (1, 4, 1900, 1970, 2000, 2023, 2024, 9999):
    for month in (1, 2, 3, 12):
        d = date(year, month, 28)
        print(
            d,
            d.weekday(),
            d.isoweekday(),
            d.isocalendar(),
            d.toordinal(),
            d.strftime("%a %A %b %B %d %j %U %W %y %Y %m %% %G-%V-%u"),
        )
        print(
            date.fromordinal(d.toordinal()) == d,
            d.ctime(),
            date.fromisoformat(d.isoformat()),
            hash(d) == hash(date(year, month, 28)),
        )
print(date.min, date.max, date.resolution, datetime.min, datetime.max, time.min, time.max, timedelta.min, timedelta.max)
spans = [
    timedelta(),
    timedelta(1),
    timedelta(-1),
    timedelta(0, 1, 5),
    timedelta(hours=25, minutes=61),
    timedelta(microseconds=-1),
    timedelta(1.5),
    timedelta(seconds=0.1),
    timedelta(weeks=2, milliseconds=3),
]
for a in spans:
    print(
        a, repr(a), a.days, a.seconds, a.microseconds, a.total_seconds(), -a, abs(a), a * 3,
        a * 0.3, a / 7, a // 7, bool(a), str(+a),
    )
    for b in spans:
        print(a + b, a - b, a < b, a == b, a >= b, end=" ")
        if b:
            print(a / b, a // b, a % b)
print(sum([timedelta(1), timedelta(2)], timedelta()), max(spans), sorted(spans)[0])
t = datetime(2024, 2, 29, 12, 30, 15, 250)
for z in (None, timezone.utc, UTC, timezone(timedelta(hours=5, minutes=30)), timezone(timedelta(hours=-3), "BRT")):
    u = t.replace(tzinfo=z)
    print(
        u, repr(u), u.isoformat(), u.utcoffset(), u.tzname(), u.dst(), u.strftime("%Y-%m-%d %H:%M:%S.%f %z %Z %I %p"), z
    )
    print(u.isoformat(" ", "minutes"), u.isoformat(timespec="milliseconds"), u.date(), u.time(), u.timetz())
    if z is not None:
        print(u.astimezone(timezone.utc), u.timestamp(), datetime.fromtimestamp(u.timestamp(), timezone.utc))
for text in ("2024-03-01", "2024-03-01T10:20", "2024-03-01 10:20:30.123456+02:00", "20240301T102030Z", "2024-W09-5"):
    print(datetime.fromisoformat(text), repr(datetime.fromisoformat(text)))
for text, form in (
    ("01/03/24 1:02 PM", "%d/%m/%y %I:%M %p"),
    ("Mar 5 2021", "%b %d %Y"),
    ("2021-060", "%Y-%j"),
    ("12:30:01.5 +0200", "%H:%M:%S.%f %z"),
):
    print(repr(datetime.strptime(text, form)))
for bad in ("2024-13-01", "x", "2024-02-30"):
    try:
        print(date.fromisoformat(bad))
    except ValueError as e:
        print("ValueError", e)
try:
    date(2023, 2, 29)
except ValueError as e:
    print(e)
try:
    print(datetime.strptime("x", "%Y"))
except ValueError as e:
    print(e)
try:
    print(t < t.replace(tzinfo=UTC))
except TypeError as e:
    print(e)
try:
    date.max + timedelta(1)
except OverflowError as e:
    print(e)
print(
    t - timedelta(days=60),
    t - datetime(2020, 1, 1),
    t.date() - date(2024, 1, 1),
    datetime.combine(date(2020, 1, 2), time(3, 4)),
)
print(
    time(1, 2, 3),
    repr(time(1, 2)),
    time(1, 2) < time(1, 3),
    time.fromisoformat("04:05:06"),
    time(5).isoformat(),
    time(23, 59).strftime("%H-%M"),
)
print(dt.date(2020, 1, 1), f"{t:%Y/%m/%d}", f"{t.date():%d.%m.}", f"{t.date()}", MINYEAR, MAXYEAR)
print(
    {date(2020, 1, 1): 1},
    [date(2020, 1, 1), timedelta(1)],
    t.weekday(),
    t.replace(hour=1, microsecond=0),
    t.isocalendar().week,
)
print(
    isinstance(t, date),
    isinstance(t, datetime),
    date(2024, 2, 29) == t.date(),
    t == datetime(2024, 2, 29, 12, 30, 15, 250),
)
