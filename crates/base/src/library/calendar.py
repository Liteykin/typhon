# Later: main January February
# Later on Windows: LocaleHTMLCalendar LocaleTextCalendar different_locale
# Calendars as numbers, as text and as HTML.
from builtins.moments import _DAYS, _MONTHS, _SHORT_DAYS, _SHORT_MONTHS
from time import struct_time
from datetime import date
from enum import IntEnum
from locale import LC_TIME, setlocale
from typing import Iterable, Iterator, Sequence

def TimeText(format: str, seconds: int, is_local: int) -> str: ...

class IllegalMonthError(ValueError, IndexError):
    def __init__(self, month: int) -> None:
        self.month = month
        super().__init__(month)

    def __str__(self) -> str:
        return f"bad month number {self.month!r}; must be 1-12"

class IllegalWeekdayError(ValueError):
    def __init__(self, weekday: int) -> None:
        self.weekday = weekday
        super().__init__(weekday)

    def __str__(self) -> str:
        return f"bad weekday number {self.weekday!r}; must be 0 (Monday) to 6 (Sunday)"

class Month(IntEnum):
    JANUARY = 1
    FEBRUARY = 2
    MARCH = 3
    APRIL = 4
    MAY = 5
    JUNE = 6
    JULY = 7
    AUGUST = 8
    SEPTEMBER = 9
    OCTOBER = 10
    NOVEMBER = 11
    DECEMBER = 12

    def __repr__(self) -> str:
        return "calendar." + self.name

class Day(IntEnum):
    MONDAY = 0
    TUESDAY = 1
    WEDNESDAY = 2
    THURSDAY = 3
    FRIDAY = 4
    SATURDAY = 5
    SUNDAY = 6

    def __repr__(self) -> str:
        return "calendar." + self.name

JANUARY = Month.JANUARY
FEBRUARY = Month.FEBRUARY
MARCH = Month.MARCH
APRIL = Month.APRIL
MAY = Month.MAY
JUNE = Month.JUNE
JULY = Month.JULY
AUGUST = Month.AUGUST
SEPTEMBER = Month.SEPTEMBER
OCTOBER = Month.OCTOBER
NOVEMBER = Month.NOVEMBER
DECEMBER = Month.DECEMBER
MONDAY = Day.MONDAY
TUESDAY = Day.TUESDAY
WEDNESDAY = Day.WEDNESDAY
THURSDAY = Day.THURSDAY
FRIDAY = Day.FRIDAY
SATURDAY = Day.SATURDAY
SUNDAY = Day.SUNDAY

EPOCH = 1970
mdays: list[int] = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]

# The names of days or months in the language of the program. The one at 0 can be empty.
class _Names:
    def __init__(self, names: list[str], before: int) -> None:
        self._names = names
        self._before = before

    def _all(self) -> list[str]:
        return [""] * self._before + self._names

    def __len__(self) -> int:
        return self._before + len(self._names)

    def __iter__(self) -> Iterator[str]:
        yield from self._all()

    def __contains__(self, name: str) -> bool:
        return name in self._all()

    def __getitem__(self, place: int) -> str:
        return self._names[place - self._before] if place >= self._before else self._all()[place]

# Some languages write the name of a month differently if there is no day before it.
class _NamesAlone(_Names):
    def __init__(self, names: list[str], format: str) -> None:
        super().__init__(names, 1)
        self._format = format

    def _all(self) -> list[str]:
        days = [(date(2001, month + 1, 1).toordinal() - 719163) * 86400 for month in range(12)]
        return ["", *[TimeText(self._format, day, 0) for day in days]]

    def __getitem__(self, place: int) -> str:
        return self._all()[place]

day_name: _Names = _Names(_DAYS, 0)
day_abbr: _Names = _Names(_SHORT_DAYS, 0)
month_name: _Names = _Names(_MONTHS, 1)
month_abbr: _Names = _Names(_SHORT_MONTHS, 1)
standalone_month_name: _Names = _NamesAlone(_MONTHS, "%OB")
standalone_month_abbr: _Names = _NamesAlone(_SHORT_MONTHS, "%Ob")

def isleap(year: int) -> bool:
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)

def leapdays(y1: int, y2: int) -> int:
    def before(year: int) -> int:
        return (year - 1) // 4 - (year - 1) // 100 + (year - 1) // 400
    return before(y2) - before(y1)

def weekday(year: int, month: int, day: int) -> Day:
    if not 1 <= year <= 9999:
        # The calendar repeats itself after 400 years.
        year = 2000 + year % 400
    return Day(date(year, month, day).weekday())

def monthrange(year: int, month: int) -> tuple[Day, int]:
    if not 1 <= month <= 12:
        raise IllegalMonthError(month)
    return weekday(year, month, 1), mdays[month] + (month == 2 and isleap(year))

def _weeks[T](days: list[T]) -> list[list[T]]:
    return [days[at:at + 7] for at in range(0, len(days), 7)]

class Calendar:
    def __init__(self, firstweekday: int = 0) -> None:
        self._first = firstweekday

    @property
    def firstweekday(self) -> int:
        return self._first % 7

    @firstweekday.setter
    def firstweekday(self, firstweekday: int) -> None:
        self._first = firstweekday

    def getfirstweekday(self) -> int:
        return self._first % 7

    def setfirstweekday(self, firstweekday: int) -> None:
        self._first = firstweekday

    def iterweekdays(self) -> Iterator[int]:
        for day in range(self.firstweekday, self.firstweekday + 7):
            yield day % 7

    # The day of the month that the first week starts with, where the first one is 1, and the
    # first day after the last week.
    def _limits(self, year: int, month: int) -> tuple[int, int]:
        weekday, days = monthrange(year, month)
        start = 1 - (weekday - self.firstweekday) % 7
        return start, start + (days - start) // 7 * 7 + 7

    def itermonthdays(self, year: int, month: int) -> Iterator[int]:
        days = monthrange(year, month)[1]
        start, end = self._limits(year, month)
        for day in range(start, end):
            yield day if 1 <= day <= days else 0

    def itermonthdays2(self, year: int, month: int) -> Iterator[tuple[int, int]]:
        for place, day in enumerate(self.itermonthdays(year, month), self.firstweekday):
            yield day, place % 7

    def itermonthdays3(self, year: int, month: int) -> Iterator[tuple[int, int, int]]:
        days = monthrange(year, month)[1]
        start, end = self._limits(year, month)
        for day in range(start, end):
            if day < 1:
                before, last = (year - 1, 12) if month == 1 else (year, month - 1)
                yield before, last, monthrange(before, last)[1] + day
            elif day <= days:
                yield year, month, day
            else:
                after, next = (year + 1, 1) if month == 12 else (year, month + 1)
                yield after, next, day - days

    def itermonthdays4(self, year: int, month: int) -> Iterator[tuple[int, int, int, int]]:
        for place, (y, m, d) in enumerate(self.itermonthdays3(year, month)):
            yield y, m, d, (self.firstweekday + place) % 7

    def itermonthdates(self, year: int, month: int) -> Iterator[date]:
        for y, m, d in self.itermonthdays3(year, month):
            yield date(y, m, d)

    def monthdatescalendar(self, year: int, month: int) -> list[list[date]]:
        return _weeks(list(self.itermonthdates(year, month)))

    def monthdays2calendar(self, year: int, month: int) -> list[list[tuple[int, int]]]:
        return _weeks(list(self.itermonthdays2(year, month)))

    def monthdayscalendar(self, year: int, month: int) -> list[list[int]]:
        return _weeks(list(self.itermonthdays(year, month)))

    def yeardatescalendar(self, year: int, width: int = 3) -> list[list[list[list[date]]]]:
        months = [self.monthdatescalendar(year, month) for month in range(1, 13)]
        return [months[at:at + width] for at in range(0, 12, width)]

    def yeardays2calendar(self, year: int, width: int = 3) -> list[list[list[list[tuple[int, int]]]]]:
        months = [self.monthdays2calendar(year, month) for month in range(1, 13)]
        return [months[at:at + width] for at in range(0, 12, width)]

    def yeardayscalendar(self, year: int, width: int = 3) -> list[list[list[list[int]]]]:
        months = [self.monthdayscalendar(year, month) for month in range(1, 13)]
        return [months[at:at + width] for at in range(0, 12, width)]

class TextCalendar(Calendar):
    def prweek(self, theweek: list[tuple[int, int]], width: int) -> None:
        print(self.formatweek(theweek, width), end="")

    def formatday(self, day: int, weekday: int, width: int) -> str:
        return ("" if day == 0 else f"{day:2d}").center(width)

    def formatweek(self, theweek: list[tuple[int, int]], width: int) -> str:
        return " ".join([self.formatday(day, weekday, width) for day, weekday in theweek])

    def formatweekday(self, day: int, width: int) -> str:
        names = day_name if width >= 9 else day_abbr
        return names[day][:width].center(width)

    def formatweekheader(self, width: int) -> str:
        return " ".join([self.formatweekday(day, width) for day in self.iterweekdays()])

    def formatmonthname(self, theyear: int, themonth: int, width: int, withyear: bool = True) -> str:
        if not 1 <= themonth <= 12:
            raise IllegalMonthError(themonth)
        name = month_name[themonth]
        return (f"{name} {theyear!r}" if withyear else name).center(width)

    def prmonth(self, theyear: int, themonth: int, w: int = 0, l: int = 0) -> None:
        print(self.formatmonth(theyear, themonth, w, l), end="")

    def formatmonth(self, theyear: int, themonth: int, w: int = 0, l: int = 0) -> str:
        width = max(2, w)
        lines = [self.formatmonthname(theyear, themonth, 7 * width + 6), self.formatweekheader(width)]
        lines += [self.formatweek(week, width) for week in self.monthdays2calendar(theyear, themonth)]
        end = "\n" * max(1, l)
        return "".join([line.rstrip() + end for line in lines])

    def formatyear(self, theyear: int, w: int = 2, l: int = 1, c: int = 6, m: int = 3) -> str:
        w = max(2, w)
        c = max(2, c)
        width = 7 * w + 6
        end = "\n" * max(1, l)
        text = repr(theyear).center(width * m + c * (m - 1)).rstrip() + end
        header = self.formatweekheader(w)
        month = 1
        for row in self.yeardays2calendar(theyear, m):
            names = [self.formatmonthname(theyear, month + place, width, False) for place in range(len(row))]
            month += len(row)
            lines = [names, [header] * len(row)]
            for week in range(max([len(weeks) for weeks in row])):
                lines.append([self.formatweek(weeks[week], w) if week < len(weeks) else "" for weeks in row])
            text += end + "".join([formatstring(line, width, c).rstrip() + end for line in lines])
        return text

    def pryear(self, theyear: int, w: int = 0, l: int = 0, c: int = 6, m: int = 3) -> None:
        print(self.formatyear(theyear, w, l, c, m), end="")

class HTMLCalendar(Calendar):
    cssclasses: list[str] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
    cssclasses_weekday_head: list[str] = cssclasses
    cssclass_noday = "noday"
    cssclass_month_head = "month"
    cssclass_month = "month"
    cssclass_year_head = "year"
    cssclass_year = "year"

    def formatday(self, day: int, weekday: int) -> str:
        if day == 0:
            return f'<td class="{self.cssclass_noday}">&nbsp;</td>'
        return f'<td class="{self.cssclasses[weekday]}">{day}</td>'

    def formatweek(self, theweek: list[tuple[int, int]]) -> str:
        return "<tr>" + "".join([self.formatday(day, weekday) for day, weekday in theweek]) + "</tr>"

    def formatweekday(self, day: int) -> str:
        return f'<th class="{self.cssclasses_weekday_head[day]}">{day_abbr[day]}</th>'

    def formatweekheader(self) -> str:
        return "<tr>" + "".join([self.formatweekday(day) for day in self.iterweekdays()]) + "</tr>"

    def formatmonthname(self, theyear: int, themonth: int, withyear: bool = True) -> str:
        if not 1 <= themonth <= 12:
            raise IllegalMonthError(themonth)
        name = f"{month_name[themonth]} {theyear}" if withyear else month_name[themonth]
        return f'<tr><th colspan="7" class="{self.cssclass_month_head}">{name}</th></tr>'

    def formatmonth(self, theyear: int, themonth: int, withyear: bool = True) -> str:
        lines = [f'<table class="{self.cssclass_month}">', self.formatmonthname(theyear, themonth, withyear),
                 self.formatweekheader()]
        lines += [self.formatweek(week) for week in self.monthdays2calendar(theyear, themonth)]
        return "\n".join(lines) + "\n</table>\n"

    def formatyear(self, theyear: int, width: int = 3) -> str:
        width = max(width, 1)
        text = f'<table class="{self.cssclass_year}">\n'
        text += f'<tr><th colspan="{width}" class="{self.cssclass_year_head}">{theyear}</th></tr>'
        for first in range(1, 13, width):
            after = min(first + width, 13)
            cells = [f"<td>{self.formatmonth(theyear, month, False)}</td>" for month in range(first, after)]
            text += "<tr>" + "".join(cells) + "</tr>"
        return text + "</table>"

    def formatyearpage(
        self, theyear: int, width: int = 3, css: str | None = "calendar.css", encoding: str | None = None
    ) -> bytes:
        if encoding is None:
            encoding = "utf-8"
        style = "" if css is None else f'<link rel="stylesheet" href="{css}">\n'
        lines = [
            "<!DOCTYPE html>", '<html lang="en">', "<head>", f'<meta charset="{encoding}">',
            '<meta name="viewport" content="width=device-width, initial-scale=1">',
            f"<title>Calendar for {theyear}</title>", "<style>", ":root { color-scheme: light dark; }",
            "table.year { border: solid; }", "table.year > tbody > tr > td { border: solid; vertical-align: top; }",
            f"</style>\n{style}</head>", f"<body>\n{self.formatyear(theyear, width)}</body>", "</html>\n",
        ]
        page = "\n".join(lines)
        return page.encode(encoding, "xmlcharrefreplace")

c: TextCalendar = TextCalendar()

def firstweekday() -> int:
    return c.getfirstweekday()

def setfirstweekday(firstweekday: int) -> None:
    if not 0 <= firstweekday <= 6:
        raise IllegalWeekdayError(firstweekday)
    c.firstweekday = firstweekday

def monthcalendar(year: int, month: int) -> list[list[int]]:
    return c.monthdayscalendar(year, month)

def prweek(theweek: list[tuple[int, int]], width: int) -> None:
    c.prweek(theweek, width)

def week(theweek: list[tuple[int, int]], width: int) -> str:
    return c.formatweek(theweek, width)

def weekheader(width: int) -> str:
    return c.formatweekheader(width)

def prmonth(theyear: int, themonth: int, w: int = 0, l: int = 0) -> None:
    c.prmonth(theyear, themonth, w, l)

def month(theyear: int, themonth: int, w: int = 0, l: int = 0) -> str:
    return c.formatmonth(theyear, themonth, w, l)

def calendar(theyear: int, w: int = 2, l: int = 1, c: int = 6, m: int = 3) -> str:
    return _c.formatyear(theyear, w, l, c, m)

def prcal(theyear: int, w: int = 0, l: int = 0, c: int = 6, m: int = 3) -> None:
    _c.pryear(theyear, w, l, c, m)

_c: TextCalendar = c

def formatstring(cols: Iterable[str], colwidth: int = 20, spacing: int = 6) -> str:
    return (" " * spacing).join([col.center(colwidth) for col in cols])

def format(cols: Iterable[str], colwidth: int = 20, spacing: int = 6) -> None:
    print(formatstring(cols, colwidth, spacing))

def timegm(tuple: struct_time) -> int:
    return _seconds_of(tuple[:6])

def timegm(tuple: tuple[int, ...]) -> int:
    return _seconds_of(tuple[:6])

def _seconds_of(parts: tuple[int, ...]) -> int:
    year, month, day, hour, minute, second = parts
    days = date(year, month, 1).toordinal() - 719163 + day - 1
    return ((days * 24 + hour) * 60 + minute) * 60 + second

class different_locale:
    def __init__(self, locale: str) -> None:
        self.locale = locale
        self.oldlocale: str | None = None

    def __enter__(self) -> None:
        self.oldlocale = setlocale(LC_TIME)
        setlocale(LC_TIME, self.locale)

    def __exit__(self, *args: object) -> None:
        setlocale(LC_TIME, self.oldlocale)

# The one of the program, or that of the user if nobody chose one.
def _usual_locale() -> str:
    locale = setlocale(LC_TIME)
    if locale == "C":
        with different_locale(""):
            locale = setlocale(LC_TIME)
    return locale

class LocaleTextCalendar(TextCalendar):
    def __init__(self, firstweekday: int = 0, locale: str | None = None) -> None:
        super().__init__(firstweekday)
        self.locale = _usual_locale() if locale is None else locale

    def formatweekday(self, day: int, width: int) -> str:
        with different_locale(self.locale):
            return super().formatweekday(day, width)

    def formatmonthname(self, theyear: int, themonth: int, width: int, withyear: bool = True) -> str:
        with different_locale(self.locale):
            return super().formatmonthname(theyear, themonth, width, withyear)

class LocaleHTMLCalendar(HTMLCalendar):
    def __init__(self, firstweekday: int = 0, locale: str | None = None) -> None:
        super().__init__(firstweekday)
        self.locale = _usual_locale() if locale is None else locale

    def formatweekday(self, day: int) -> str:
        with different_locale(self.locale):
            return super().formatweekday(day)

    def formatmonthname(self, theyear: int, themonth: int, withyear: bool = True) -> str:
        with different_locale(self.locale):
            return super().formatmonthname(theyear, themonth, withyear)
