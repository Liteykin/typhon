import sys
import time

# A number of two types, for a parameter of the library that can also be `None`.
numbers: list[int | float] = [0, 86400, 2.5, len(sys.argv), -1.5]
for number in numbers:
    print(number, time.gmtime(number)[:6], time.asctime(time.gmtime(number)))
maybe: list[int | float | None] = [7, 1e9, None]
for some in maybe:
    print(some, time.gmtime(some)[0] >= 2026 if some is None else time.gmtime(some)[:6])
    now = time.gmtime(some).tm_year
    print(now >= 2026)
