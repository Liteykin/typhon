# Only on Windows: other systems know the time for more years.
"""The first and the last moment for which Windows knows the time of day."""

import os
import time
from collections.abc import Callable
from datetime import datetime, timedelta, timezone

FIRST, LAST = -11644473600, 32536850399


def attempt(what: str, work: Callable[[], object]) -> None:
    try:
        print(what, work())
    except (OverflowError, OSError, ValueError) as problem:
        print(what, type(problem).__name__, problem)


for moment in (FIRST - 1, FIRST, -1, 0, LAST, LAST + 1, -(2**62), 2**62, 2**70, -1e300, 1e300, FIRST - 0.5, LAST + 0.5):
    attempt(f"gmtime({moment})", lambda: time.gmtime(moment))
    attempt(f"datetime({moment}, utc)", lambda: datetime.fromtimestamp(moment, timezone.utc))
for moment in (FIRST - 1, -(2**62), 2**62, LAST + 86400):
    attempt(f"localtime({moment})", lambda: time.localtime(moment))
    attempt(f"ctime({moment})", lambda: time.ctime(moment))
    attempt(f"datetime({moment})", lambda: datetime.fromtimestamp(moment))

# Everywhere on Earth, it is less than a day earlier or later.
for moment in (FIRST + 3 * 86400, LAST - 3 * 86400):
    local = datetime.fromtimestamp(moment)
    print(local.timestamp() == moment, time.localtime(moment)[:6] == local.timetuple()[:6])
    print(abs(local - (datetime(1970, 1, 1) + timedelta(seconds=moment))) < timedelta(days=1))
attempt("the first day", datetime(1601, 1, 1).timestamp)
attempt("before it", datetime(1600, 1, 1).timestamp)
attempt("after the last day", datetime(3001, 2, 1).timestamp)
attempt("a time without a zone", lambda: datetime(3001, 2, 1).astimezone(timezone.utc))
attempt("mktime", lambda: time.mktime((3001, 2, 1, 0, 0, 0, 0, 0, 0)))
attempt("mktime", lambda: time.mktime((1960, 2, 1, 0, 0, 0, 0, 0, 0)))
print(time.localtime(-1).tm_isdst, repr(datetime(1969, 7, 1).strftime("%Z")))

# The C library has rules of its own for a zone in this variable, and none for times before 1970.
os.environ["TZ"] = "ABC-3"
for moment in (0, LAST, 32536799999, 32536800000):
    attempt(f"with a zone, localtime({moment})", lambda: time.localtime(moment))
