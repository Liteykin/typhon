# Only on Unix: Windows doesn't change the time zone of a program that runs.
"""Moments by the clock of a place that turns it twice a year, also those that it shows twice or never."""

import os
import time
from collections.abc import Callable
from datetime import date, datetime, timedelta, timezone, tzinfo


class Unknown(tzinfo):
    """A zone that says nothing about itself."""

    def utcoffset(self, moment: datetime | None) -> timedelta | None:
        return None

    def dst(self, moment: datetime | None) -> timedelta | None:
        return None

    def tzname(self, moment: datetime | None) -> str | None:
        return None

    def __repr__(self) -> str:
        return "Unknown()"


def said(run: Callable[[], object]) -> str:
    try:
        return str(run())
    except (TypeError, ValueError, OverflowError) as error:
        return f"{type(error).__name__} {error}"


half = timedelta(minutes=30)
for place in ("CET-1CEST,M3.5.0,M10.5.0/3", "EST5EDT,M3.2.0,M11.1.0", "<+1030>-10:30<+11>-11,M10.1.0,M4.1.0", "UTC0"):
    os.environ["TZ"] = place
    time.tzset()
    print(place, time.tzname)
    for turn in (datetime(2024, 3, 31, 1), datetime(2024, 3, 10, 1), datetime(2024, 4, 7),
                 datetime(2024, 10, 27, 1), datetime(2024, 11, 3), datetime(2024, 10, 6, 1)):
        shown: list[str] = []
        for step in range(6):
            moment = turn + step * half
            for fold in (0, 1):
                seconds = moment.replace(fold=fold).timestamp()
                back = datetime.fromtimestamp(seconds)
                aware = moment.replace(fold=fold).astimezone()
                shown.append(f"{seconds / 60:.0f}/{back:%H:%M}/{back.fold}/{aware:%z}")
        print(turn, *shown)
        there = turn.replace(tzinfo=timezone.utc).astimezone()
        print(turn.astimezone(timezone.utc), there, time.mktime(turn.timetuple()))

print("== compared")
days = [date(2024, 2, 29), date(2023, 12, 31), date(2024, 3, 1)]
print(days[0] < days[1], days[0] <= days[0], days[1] > days[2], days[2] >= days[0], min(days), max(days), sorted(days))
day: date = datetime(2024, 1, 1) if len(days) > 2 else days[0]
for ask in (lambda: days[0] == day, lambda: day > days[0]):
    print(said(ask))
one = datetime(2024, 1, 2, tzinfo=Unknown())
two = datetime(2024, 1, 1, 12, tzinfo=Unknown())
print(one - two, one > two, one == two, said(lambda: one - datetime(2024, 1, 1)), one.utcoffset(), one.tzname(), one)
print(said(lambda: one - datetime(2024, 1, 1, tzinfo=timezone.utc)))
print(said(lambda: one < datetime(2024, 1, 1, tzinfo=timezone.utc)), repr(one))
