"""Dates, times and tuples with them as the keys of a dictionary, also where the key is missing."""

from collections import defaultdict
from datetime import date, datetime, time, timedelta, timezone

born = date(1815, 12, 10)
days = {born: "Ada", date.max: "last"}
print(days[born], days[date(9999, 12, 31)], days.pop(date.max), len(days))
try:
    print(days[date.min])
except KeyError as error:
    print(repr(error), error.args[0] == date.min)


def busiest(visits: list[tuple[date, time]]) -> tuple[date, int]:
    """The day with the most visits. Each day gets its key by itself."""
    count: defaultdict[date, int] = defaultdict(int)
    for day, _ in visits:
        count[day] += 1
    best = max(count, key=lambda day: count[day])
    return best, count[best]


noon = time(12)
print(busiest([(born, noon), (born, time.max), (born + date.resolution, time.min)]))

seats = {(born, noon): 3}
seats[born, noon] -= 1
print(seats[born, noon], seats)
try:
    del seats[born, time.max]
except KeyError as error:
    print(error)

hours = {noon: "lunch"}
print(hours[time(12, 0)])
moments = {datetime(2000, 1, 1, tzinfo=timezone.utc): 1}
print(moments[datetime(2000, 1, 1, 1, tzinfo=timezone(timedelta(hours=1)))])

try:
    raise ValueError(born)
except ValueError as error:
    print(error, error.args)
