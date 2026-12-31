# Only on Unix: Windows has no files with time zones.
"""Times that the clock of a zone shows twice or never: how they compare, and their hashes."""
from datetime import datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

berlin = ZoneInfo("Europe/Berlin")
paris = ZoneInfo("Europe/Paris")
utc = timezone.utc
twice = datetime(2024, 10, 27, 2, 30, tzinfo=berlin)
never = datetime(2024, 3, 31, 2, 30, tzinfo=berlin)
usual = datetime(2024, 6, 1, 2, 30, tzinfo=berlin)

for moment in (twice, twice.replace(fold=1), never, never.replace(fold=1), usual):
    same = moment.astimezone(utc)
    print(moment == same, same == moment, moment != same, moment < same, moment <= same, moment >= same, moment - same)
    print(hash(moment) == hash(same), moment == moment.astimezone(paris), moment in [same], {same: 1}.get(moment))

second = twice.replace(fold=1)
print(twice == second, hash(twice) == hash(second), twice < second, second - twice, len({twice, second}))
print(datetime(2024, 10, 27, 2, 45, tzinfo=berlin) > datetime(2024, 10, 27, 2, 40, fold=1, tzinfo=berlin))
print(usual == datetime(2024, 6, 1, 2, 30), usual != datetime(2024, 6, 1, 2, 30))
print(time(1, tzinfo=utc) == time(1), time(1, tzinfo=utc) == time(2, tzinfo=timezone(timedelta(hours=1))))
for first, other in ((usual, datetime(2024, 1, 1)), (datetime(2024, 1, 1), usual)):
    try:
        print(first < other)
    except TypeError as error:
        print(error)
print(divmod(timedelta(1), timedelta(hours=5)), divmod(timedelta(-1), timedelta(hours=7)))
