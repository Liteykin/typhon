# Only on Unix: Windows has no `tzset`.
"""The local time zone, when a program sets it."""

import datetime
import os
import sys
import time

moments = [1_700_000_000 + 7_000_000 * number * len(sys.argv) for number in range(5)]
for zone in ("UTC", "America/New_York", "Asia/Kolkata", "EST5EDT", "Australia/Sydney", "", "<+03>-3"):
    os.environ["TZ"] = zone
    time.tzset()
    print(zone, time.tzname, time.timezone, time.altzone, time.daylight)
    for moment in moments:
        local = time.localtime(moment)
        print(time.strftime("%Y-%m-%d %H:%M:%S %Z %z", local), local.tm_isdst, local.tm_gmtoff, time.mktime(local) == moment)
    print(datetime.datetime.fromtimestamp(moments[1]), datetime.datetime.fromtimestamp(moments[2]).astimezone())
before = time.tzname
del os.environ["TZ"]
time.tzset()
print(time.tzname != before)
