"""`calendar`: months and years as text and as HTML, and what is wrong with a month."""

import calendar
from calendar import HTMLCalendar, TextCalendar, monthrange
from collections.abc import Callable


def attempt(act: Callable[[], object]) -> None:
    try:
        print(act())
    except calendar.IllegalMonthError as error:
        print("month", error.month, error, repr(error))
    except calendar.IllegalWeekdayError as error:
        print("weekday", error.weekday, error, repr(error))
    except (IndexError, ValueError) as error:
        print(type(error).__name__, error)


class Marked(HTMLCalendar):
    cssclass_noday = "empty"

    def formatday(self, day: int, weekday: int) -> str:
        return f"<td><b>{day}</b></td>" if day % 7 == 0 and day > 0 else super().formatday(day, weekday)


for year, month in ((2024, 2), (2023, 2), (1900, 2), (1, 1), (9999, 12), (2026, 11), (0, 2), (10001, 1)):
    print(year, month, monthrange(year, month), calendar.isleap(year))
    print(calendar.monthcalendar(year, month))
print(calendar.leapdays(1999, 2025), calendar.leapdays(-5, 2000), calendar.weekday(2024, 2, 29))
for number in (0, 13):
    attempt(lambda: monthrange(2024, number))
    attempt(lambda: calendar.month(2024, number))
    attempt(lambda: calendar.weekday(2024, number, 1))
attempt(lambda: calendar.weekday(2024, 2, 30))
attempt(lambda: calendar.month_name[13])

print(calendar.month(2024, 2), end="|\n")
print(calendar.month(2024, 2, w=5, l=2), end="|\n")
print(calendar.calendar(2025), end="|\n")
print(calendar.calendar(2024, 3, 2, 4, 5), end="|\n")
calendar.prmonth(2026, 5)
calendar.prcal(2026, m=4)
for width in (0, 1, 3, 5, 9, 12):
    print(calendar.weekheader(width), end="|\n")

print(calendar.firstweekday())
calendar.setfirstweekday(calendar.SUNDAY)
print(calendar.firstweekday(), calendar.monthcalendar(2024, 2))
print(calendar.month(2024, 9))
attempt(lambda: calendar.setfirstweekday(7))

days = calendar.Calendar(3)
print(days.firstweekday, list(days.iterweekdays()))
print(list(days.itermonthdates(2024, 12))[-3:], list(days.itermonthdays(2024, 2)))
print(list(days.itermonthdays2(2024, 2))[-4:], list(days.itermonthdays3(2024, 12))[-5:])
print(list(days.itermonthdays3(2024, 1))[:5], list(days.itermonthdays4(2024, 3))[:5])
print(days.monthdatescalendar(2024, 2)[-1], days.monthdays2calendar(2024, 2)[0], days.monthdayscalendar(2024, 7))
print(len(days.yeardatescalendar(2024)), len(days.yeardays2calendar(2024, 5)), days.yeardayscalendar(2024, 6)[1][2])
days.firstweekday = 8
print(days.firstweekday, days.getfirstweekday())
days.setfirstweekday(5)
print(days.firstweekday)

page = HTMLCalendar(calendar.SUNDAY)
print(page.formatmonth(2024, 2), page.formatmonth(2024, 2, withyear=False))
print(page.formatyear(2024, 4))
print(page.formatyearpage(2024).decode()[:400], page.formatyearpage(2024, css=None)[:200])
print(Marked().formatmonth(2026, 2))

text = TextCalendar(calendar.WEDNESDAY)
print(text.formatweek([(1, 2), (0, 3)], 4), text.formatweekday(2, 2), text.formatweekday(2, 10), end="|\n")
print(text.formatmonthname(2024, 2, 30), text.formatmonthname(2024, 2, 5, False), end="|\n")
text.prmonth(2024, 2)
text.pryear(2024)

print(list(calendar.month_name), calendar.month_abbr[4], list(calendar.day_name), calendar.day_abbr[-1])
print(len(calendar.month_name), "May" in calendar.month_name, [name[0] for name in calendar.day_name])
print(calendar.JANUARY, repr(calendar.JANUARY), calendar.Day(3), repr(calendar.Day.FRIDAY), [*calendar.Month][:3])
print(calendar.timegm((2024, 2, 29, 12, 30, 1)), calendar.timegm((1969, 12, 31, 23, 59, 59, 0, 0, 0)))
print(calendar.formatstring(["a", "bb"], 5, 3), end="|\n")


def other_first_day() -> None:
    calendar.setfirstweekday(calendar.SUNDAY)
    days = calendar.TextCalendar(6).monthdays2calendar(2024, 2)[0]
    calendar.prweek(days, 3)
    print(repr(calendar.week(days, 2)))
    calendar.format(["one", "two"], 5, 1)
    calendar.TextCalendar(6).prweek(days, 2)
    print()
    calendar.setfirstweekday(calendar.MONDAY)
    for month in (0, 13):
        try:
            print(calendar.HTMLCalendar().formatmonthname(2024, month))
        except ValueError as error:
            print(type(error).__name__, error)
    print(calendar.standalone_month_name[2], list(calendar.standalone_month_abbr)[:3])


other_first_day()
